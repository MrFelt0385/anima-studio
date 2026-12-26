#!/usr/bin/env python3
"""LongMemEval S (haystack complet) — pipeline v34, bloc ECHOS remplacé par le
TEXTE INTÉGRAL des 3 sessions choisies par le sélecteur BM25+dense (b+d0.5).

Usage : python3 bench_v34_s_sel5_t_ng.py [N_PAR_TYPE]   (défaut 500 = toutes)
Écrit bench_v34_s_sel5_t_ng_sortie.txt + bench_v34_s_sel5_t_ng_resultats.json
"""
import json, re, sys, random, math, datetime as _dt
from collections import Counter
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
from collections import defaultdict

HERE = Path(__file__).resolve().parent
src = (HERE / "bench_v14.py").read_text()
pre = src.split('print("LME 500')[0]
g = {"__file__": str(HERE / "bench_v14.py"), "__name__": "v14"}
exec(compile(pre, "v14", "exec"), g)
raw_ask = g["raw_ask"]; ask = g["ask"]; JP = g["JP"]; bm25_idx = g["bm25_idx"]; prep_lme = g["prep_lme"]
tok = g["tok"]

def _ng4(w):
    return [w[i:i+4] for i in range(0, len(w) - 3)] if len(w) >= 4 else []

def tok_ng(s):
    ws = tok(s)
    out = list(ws)
    for w in ws:
        out.extend(_ng4(w))
    return out

def bm25_idx_ng(docs, df, n, avgdl, q, k=30, expand=5):
    qt = list(dict.fromkeys(tok_ng(q)))
    def score(terms):
        sc = []
        for i, c in enumerate(docs):
            s = 0.0
            for t in terms:
                f = c.get(t, 0)
                if f: s += math.log(1 + (n - df[t] + 0.5) / (df[t] + 0.5)) * f * 2.2 / (f + 1.2 * (1 - 0.75 + 0.75 * sum(c.values()) / max(1, avgdl)))
            sc.append((s, i))
        sc.sort(reverse=True); return sc
    sc = score(qt)
    if expand:
        add = []
        for s, i in sc[:3]:
            if s <= 0: break
            for w, cnt in docs[i].items():
                if w not in qt and w not in add and df[w] <= 0.15 * n and len(w) > 3 and not w.isdigit():
                    add.append((w, cnt))
        add.sort(key=lambda x: -x[1] * math.log(1 + n / max(1, df[x[0]])))
        sc = score(qt + [w for w, _ in add[:expand]])
    return [i for s, i in sc[:k] if s > 0]

S_FILE = HERE / "longmemeval_s_cleaned.json"
D = json.loads(S_FILE.read_text())

# --- sélecteur BM25 + dense (b+d0.5, mesuré : @1 .846 @3 .944) ---
import numpy as np
from sentence_transformers import SentenceTransformer
EMB = np.load(HERE / "retrieval_sessions_e5.npy")
IDX = json.loads((HERE / "retrieval_sessions_index.json").read_text())
_qslices = {}
for _i, (_qi, _si) in enumerate(IDX):
    _qslices.setdefault(_qi, [_i, _i])[1] = _i + 1
_qmodel = SentenceTransformer("intfloat/multilingual-e5-small", device="cpu", local_files_only=True)
QE = np.asarray(_qmodel.encode(["query: " + q["question"] for q in D], batch_size=64,
                               normalize_embeddings=True, show_progress_bar=False), dtype="float32")
QINDEX = {id(q): i for i, q in enumerate(D)}

def _norm(dd):
    v = np.array(list(dd.values()), dtype=float)
    lo, hi = float(v.min()), float(v.max())
    return {k: (x - lo) / (hi - lo + 1e-9) for k, x in dd.items()}

def select_sids(q, ii, line_sess, w=0.5, k=3):
    sids = q["haystack_session_ids"]
    qi = QINDEX[id(q)]
    sl = slice(*_qslices[qi])
    sims = EMB[sl] @ QE[qi]
    dense = {sids[j]: float(sims[j]) for j in range(len(sids)) if j < len(sims)}
    bm = {}
    for pos, i in enumerate(ii):
        if i < len(line_sess):
            bm.setdefault(line_sess[i], float(len(ii) - pos))
    bm_all = {s: bm.get(s, 0.0) for s in sids}
    nb, nd = _norm(bm_all), _norm(dense)
    sc = {s: nb.get(s, 0.0) + w * nd.get(s, 0.0) for s in sids}
    return sorted(sids, key=lambda s: -sc[s])[:k]


SYS_OBS = ("You are an observer. Read the transcript and output a compact dated observation log. "
           "One line per important fact, grouped by date, with a priority emoji: 🔴 important, 🟡 to verify, 🟢 info. "
           "Output only the lines.")
SYS_REF = "You are a reflector. Condense this observation log to its essential lines (max 120), keeping dates, numbers and every 🔴 item. Output only the lines."
SYS_T = ("You answer from the CONTEXT in one short sentence. Statements the user made about themselves are authoritative facts. "
         "When facts conflict, the most recent one by date/time wins. "
         "For time questions: the question date is given in the CONTEXT (LE LEVIER). Session dates appear as ### YYYY/MM/DD at the top of each block, "
         "and each date is also given as J-N days before the question. Locate the event date(s) in the CONTEXT, then compute the difference "
         "(days/weeks/months) step by step before answering. Count full weeks by dividing days by 7, months by 30, and say the number.")

def compact(obs, q=None):
    qd = None
    if q:
        m = re.search(r"(\d{4})[/-](\d{2})[/-](\d{2})", str(q.get("question_date") or ""))
        if m:
            try: qd = _dt.date(int(m.group(1)), int(m.group(2)), int(m.group(3)))
            except Exception: qd = None
    seen, groups, order, other = set(), {}, [], []
    for l in (obs or "").split("\n"):
        l = l.strip()
        if not l: continue
        k = re.sub(r"\s+", " ", l.lower())
        if k in seen: continue
        seen.add(k)
        m = re.match(r"^[-*]\s*(\d{4})-(\d{2})-(\d{2})(?:[\sT]+(\d{2}:\d{2}))?\s*[—–-]?\s*(.*)$", l)
        if m:
            d = f"{m.group(1)}-{m.group(2)}-{m.group(3)}"
            if d not in groups: groups[d] = []; order.append(d)
            _t = (m.group(4) + " ") if m.group(4) else ""
            groups[d].append((_t + m.group(5)).strip())
        else: other.append(l)
    out = []
    for d in order:
        tag = ""
        if qd:
            try: tag = f" J-{(qd - _dt.date(int(d[:4]), int(d[5:7]), int(d[8:10]))).days}"
            except Exception: pass
        out.append(f"### {d}{tag}\n" + "\n".join("- " + r for r in groups[d] if r))
    out += other
    return "\n".join(x for x in out if x)

def flat(q):
    out = []
    for sess, date in zip(q["haystack_sessions"], q["haystack_dates"]):
        d = date.replace("/", "-")
        for t in sess: out.append(f"{d} {t.get('role', '?')}: {(t.get('content') or '')[:300]}")
    return "\n".join(out)

def compress(txt):
    chunks = [txt[i:i+60000] for i in range(0, len(txt), 60000)] or [""]
    parts = [raw_ask(SYS_OBS, c, 1800) for c in chunks]
    obs = "\n".join(p for p in parts if p)
    if len(obs) > 30000:
        obs = raw_ask(SYS_REF, obs[:60000], 2500)
    return obs

def _d(s):
    m = re.search(r"(\d{4})[/-](\d{2})[/-](\d{2})", str(s or ""))
    if not m: return None
    try: return _dt.date(int(m.group(1)), int(m.group(2)), int(m.group(3)))
    except Exception: return None

def fulcrum(q):
    qd = _d(q.get("question_date")); ds = [d for d in (_d(x) for x in (q.get("haystack_dates") or [])) if d]
    if not qd or not ds: return ""
    first, last = min(ds), max(ds); gap = (qd - last).days
    listed = " ; ".join(f"{d.isoformat()} (J-{(qd - d).days})" for d in sorted(ds))
    return (f"- La question est posee le {qd.isoformat()} ; la derniere session date du {last.isoformat()}"
            f" ({gap} jour(s) avant la question) ; la plus ancienne du {first.isoformat()}"
            f" ({(qd - first).days} jours avant) ; {len(ds)} sessions au total."
            f"\n- Toutes les dates de session (J-N = jours avant la question) : {listed}")

def recent_lme(q, cap=4944):
    sess = q.get("haystack_sessions") or []; dates = q.get("haystack_dates") or []
    try: order = sorted(range(len(sess)), key=lambda i: str(dates[i]) if i < len(dates) else "")
    except Exception: order = list(range(len(sess)))
    out, tot = [], 0
    for i in reversed(order):
        d = dates[i] if i < len(dates) else ""
        block = [f"### {d}"]
        for t in sess[i]:
            c = (t.get("content") or "").strip()
            if c: block.append(f"{t.get('role','?')}: {c[:1500]}")
        b = "\n".join(block)
        if out and tot + len(b) > cap: break
        out.append(b); tot += len(b)
    return "\n\n".join(reversed(out)), tot

CAP = 60000

def sessions_block(q, top_sids, cap=CAP):
    sids = q["haystack_session_ids"]
    blocks, tot = [], 0
    for sid in top_sids:
        si = sids.index(sid)
        date = q["haystack_dates"][si] if si < len(q["haystack_dates"]) else ""
        body = "\n".join(f"{t.get('role','?')}: {t.get('content') or ''}" for t in q["haystack_sessions"][si])
        b = f"### {date}\n{body}"
        if tot + len(b) > cap:
            b = b[: max(0, cap - tot)]
        if b: blocks.append(b); tot += len(b)
        if tot >= cap: break
    return "\n\n".join(blocks)

def run_lme(q):
    obs = compress(flat(q))
    lines = prep_lme(q)[0]
    docs = [Counter(tok_ng(l)) for l in lines]
    df = Counter()
    for d in docs: df.update(d.keys())
    n = len(docs)
    avgdl = sum(sum(d.values()) for d in docs) / max(1, n)
    ii = bm25_idx_ng(docs, df, n, avgdl, q["question"], 30, expand=5)
    sids = q["haystack_session_ids"]
    line_sess = []
    for si, s in enumerate(q["haystack_sessions"]): line_sess += [sids[si]] * len(s)
    top_sids = select_sids(q, ii, line_sess, w=0.5, k=5)
    top = sessions_block(q, top_sids)
    obs = compact(obs, q)[:3056]
    rec, _ = recent_lme(q)
    olines = [l for l in obs.split("\n") if l.strip()]
    rappel = "\n".join(olines[-3:]) if olines else ""
    ctx = ("## THEME — OBSERVATIONS (dates, priorite, J-N)\n" + obs
           + "\n\n## LE LEVIER — REPERES DE TEMPS\n" + fulcrum(q)
           + "\n\n## VOIX FINE — SESSIONS RECENTES (texte exact, roles)\n" + rec
           + "\n\n## ECHOS — SESSIONS RETROUVEES (texte integral, roles)\n" + top
           + "\n\n## COLONNES D'ANGLE — les 3 derniers reperes (rappel)\n" + rappel)
    ans = raw_ask(SYS_T, f"CONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 70)
    o = raw_ask("", JP.prompt_for(q["question_type"], q["question"], str(q.get("answer") or ""), ans), 5)
    return {"type": q["question_type"], "j": 1 if ("yes" in o.lower() and "no" not in o.lower()) else 0}

def main():
    per_type = int(sys.argv[1]) if len(sys.argv) > 1 else 20
    seed = int(sys.argv[2]) if len(sys.argv) > 2 else 42
    by = defaultdict(list)
    for qi, q in enumerate(D): by[q["question_type"]].append(qi)
    rng = random.Random(seed)
    picked = []
    for t in sorted(by):
        picked += rng.sample(by[t], min(per_type, len(by[t])))
    picked.sort()
    sample = [D[i] for i in picked]
    print(f"Échantillon apparié : {len(sample)} questions ({per_type}/type, seed {seed})", flush=True)
    out = []
    with ThreadPoolExecutor(max_workers=8) as ex:
        for i, r in enumerate(ex.map(run_lme, sample), 1):
            out.append(r)
            if i % 10 == 0: print(f"… {i}/{len(sample)}", flush=True)
    per = defaultdict(list)
    for r in out: per[r["type"]].append(r["j"])
    lines = [f"=== ANIMA v34-SEL5+T + 4-GRAMMES — LongMemEval S — échantillon {len(sample)} ({per_type}/type, seed {seed}) ==="]
    for c in sorted(per): lines.append(f"  {c:28s} {sum(per[c])/len(per[c]):.2f} (n={len(per[c])})")
    glob = sum(r["j"] for r in out) / len(out)
    lines.append(f"  GLOBAL : {glob:.3f} ({sum(r['j'] for r in out)}/{len(out)})")
    txt = "\n".join(lines)
    (HERE / "bench_v34_s_sel5_t_ng_sortie.txt").write_text(txt + "\n")
    (HERE / "bench_v34_s_sel5_t_ng_resultats.json").write_text(json.dumps({"n": len(sample), "per_type": per_type, "seed": seed, "global": glob, "rows": out}, ensure_ascii=False))
    print(txt)

if __name__ == "__main__":
    main()

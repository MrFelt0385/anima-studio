#!/usr/bin/env python3
"""Évaluation de la SÉLECTION de sessions (sans LLM) — LongMemEval_S 500.

Pour chaque question on classe les 54 sessions par plusieurs scoreurs et on
mesure la recall@1 et recall@3 (la session-réponse est-elle dans le top ?).

Scoreurs : bm25 (max ligne), dense (e5-small), rrf, récence, et combinaisons.
Écrit selection_eval_sortie.txt + selection_eval_resultats.json
"""
import json, math, re, datetime as dt
from pathlib import Path
from collections import defaultdict, Counter
import numpy as np

HERE = Path(__file__).resolve().parent
src = (HERE / "bench_v14.py").read_text()
pre = src.split('print("LME 500')[0]
g = {"__file__": str(HERE / "bench_v14.py"), "__name__": "v14"}
exec(compile(pre, "v14", "exec"), g)
bm25_idx = g["bm25_idx"]; prep_lme = g["prep_lme"]

D = json.loads((HERE / "longmemeval_s_cleaned.json").read_text())
E = np.load(HERE / "retrieval_sessions_e5.npy")
index = json.loads((HERE / "retrieval_sessions_index.json").read_text())
from sentence_transformers import SentenceTransformer
model = SentenceTransformer("intfloat/multilingual-e5-small", device="cpu", local_files_only=True)
q_emb = np.asarray(model.encode(["query: " + q["question"] for q in D],
                                batch_size=64, normalize_embeddings=True,
                                show_progress_bar=False), dtype="float32")

def parse_date(s):
    m = re.match(r"(\d{4})/(\d{2})/(\d{2})", str(s or ""))
    if not m: return None
    return dt.date(int(m.group(1)), int(m.group(2)), int(m.group(3)))

# slices par question
q_slices = {}
for i, (qi, si) in enumerate(index):
    q_slices.setdefault(qi, [i, i])[1] = i + 1
print("index", len(index), "emb", E.shape, flush=True)

KS = (1, 3)
results = defaultdict(lambda: defaultdict(list))   # scorer -> k -> list
bytype = defaultdict(lambda: defaultdict(lambda: defaultdict(list)))

def add(scorer, k, hit, t):
    results[scorer][k].append(hit)
    bytype[t][scorer][k].append(hit)

def rank_of(scores, order=True):
    # scores: dict sid->score ; retourne liste de sids triés
    return [s for s, _ in sorted(scores.items(), key=lambda x: (-x[1] if order else x[1], x[0]))]

for qi, q in enumerate(D):
    sids = q["haystack_session_ids"]; gold = set(q["answer_session_ids"])
    lines, docs, df, n, avgdl = prep_lme(q)
    ii = bm25_idx(docs, df, n, avgdl, q["question"], 30, expand=5)
    line_sess = []
    for si, s in enumerate(q["haystack_sessions"]): line_sess += [sids[si]] * len(s)
    # --- features ---
    bm = {}
    for pos, i in enumerate(ii):
        if i < len(line_sess):
            s = line_sess[i]
            bm.setdefault(s, float(len(ii) - pos))  # proxy: rang de la 1re ligne de la session
    # dense
    sl = slice(*q_slices[qi]); sims = E[sl] @ q_emb[qi]
    dense = {sids[j]: float(sims[j]) for j in range(len(sids)) if j < len(sims)}
    # récence
    qd = parse_date(q.get("question_date"))
    rec = {}
    for j, sid in enumerate(sids):
        d = parse_date(q["haystack_dates"][j]) if j < len(q["haystack_dates"]) else None
        rec[sid] = -float((qd - d).days) if (qd and d) else -1e6
    # rrf bm25-sessions + dense (BM25 : plus grand = meilleur)
    bm_all = {s: bm.get(s, 0.0) for s in sids}
    rb = rank_of(bm_all)
    rd = rank_of(dense)
    rrf = defaultdict(float)
    for pos, s in enumerate(rb): rrf[s] += 1 / (60 + pos + 1)
    for pos, s in enumerate(rd): rrf[s] += 1 / (60 + pos + 1)
    # combinaisons
    def norm(dd):
        v = np.array(list(dd.values()), dtype=float); lo, hi = v.min(), v.max()
        return {k: (x - lo) / (hi - lo + 1e-9) for k, x in dd.items()}
    nb = norm(bm_all); nd = norm(dense); nr = norm(rec)
    comb = {f"b+d{w}": {s: nb[s] + w * nd[s] for s in sids} for w in (0.25, 0.5, 0.75, 1.0)}
    comb["bm25+rec"] = {s: nb[s] + 0.2 * nr[s] for s in sids}
    comb["b+d0.5+rec"] = {s: nb[s] + 0.5 * nd[s] + 0.2 * nr[s] for s in sids}
    scorers = {"bm25": bm_all, "dense": dense, "rrf": dict(rrf),
               "recence": rec, **comb}
    t = q["question_type"]
    for name, sc in scorers.items():
        rk = rank_of(sc)
        for k in KS:
            add(name, k, 1.0 if any(s in gold for s in rk[:k]) else 0.0, t)

out = {"n": len(D), "global": {}, "per_type": {}}
linesout = [f"=== Sélection de sessions — LongMemEval_S 500 (recall@k sur les sessions) ==="]
for name in results:
    row = {k: round(float(np.mean(results[name][k])), 3) for k in KS}
    out["global"][name] = row
    linesout.append(f"  {name:16s} @1={row[1]:.3f} @3={row[3]:.3f}")
linesout.append("--- par type (@1 / @3) ---")
for t in sorted(bytype):
    row = {}
    for name in bytype[t]:
        row[name] = {k: round(float(np.mean(bytype[t][name][k])), 3) for k in KS}
        linesout.append(f"  {t:26s} {name:16s} @1={row[name][1]:.3f} @3={row[name][3]:.3f}")
    out["per_type"][t] = row
txt = "\n".join(linesout)
print(txt)
(HERE / "selection_eval_sortie.txt").write_text(txt + "\n")
(HERE / "selection_eval_resultats.json").write_text(json.dumps(out, ensure_ascii=False, indent=1))
print("fini", flush=True)

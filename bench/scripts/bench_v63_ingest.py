#!/usr/bin/env python3
"""v63 — ingestion par session (le remède au 27,8 % de v62).

v62 : une seule passe d'extraction sur 12 sessions → ~18 occurrences, l'assistant ignoré.
v63 : une passe par session (6 à 30 lignes), faits de l'assistant inclus, dédupe.
Le reste (import dans le journal, lecture du registre, juge) est identique à v62.
Écrit logs_core_v63.jsonl.
"""
import importlib.util, json, re, subprocess, tempfile, shutil, os, sys
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("v62", HERE / "bench_v62_core.py")
v62 = importlib.util.module_from_spec(spec); spec.loader.exec_module(v62)
spec2 = importlib.util.spec_from_file_location("v59", HERE / "bench_v59_recall.py")
v59 = importlib.util.module_from_spec(spec2); spec2.loader.exec_module(v59)
m = v62.m
ask = v62.ask
v42 = v62.v42

SYS_EXTRACT2 = (
    "You are the ingestion pass of a local memory engine. You receive ONE dated session between "
    "a user and an assistant. Extract EVERY concrete occurrence a future question could ask about:\n"
    "- what the USER did or lived (bought, visited, attended, finished, moved, started...), states, "
    "facts, plans, preferences, numbers, dates, names, titles;\n"
    "- what the ASSISTANT said or recommended (advice, explanations, recommendations) — a question "
    "may ask what the assistant recommended.\n"
    "Output ONLY JSON lines, one object per line, no markdown, no numbering:\n"
    '{"date":"YYYY-MM-DD","sujet":"short lowercase topic (1-3 words)","quoi":"short neutral statement '
    '<= 15 words","statut":"fait or plan","citation":"exact quote <= 25 words copied from the text"}\n'
    "Rules: date = the date in the ### SESSION header; keep numbers, names and titles exactly as "
    "written; never invent; extract at least 6 lines and at most 30 lines."
)


def sessions_of(q, k=12, cap=55000):
    """Les mêmes sessions que v62, mais renvoyées une par une (date, sid, texte)."""
    lines, docs, df, n, avgdl = m.prep_lme(q)
    ii = m.bm25_idx(docs, df, n, avgdl, q["question"], 80, expand=5)
    sids = q["haystack_session_ids"]
    line_sess = []
    for si, s in enumerate(q["haystack_sessions"]):
        line_sess += [sids[si]] * len(s)
    top_sids = m.select_sids(q, ii, line_sess, w=0.5, k=k)
    out = []
    for sid in top_sids:
        si = sids.index(sid)
        date = q["haystack_dates"][si][:10].replace("/", "-") if si < len(q["haystack_dates"]) else ""
        body = "\n".join(
            f"{t.get('role','?')}: {(t.get('content') or '')[:3500]}" for t in q["haystack_sessions"][si]
        )
        out.append((date, sid, body))
    out.sort(key=lambda x: x[0])
    tot, keep = 0, []
    for d, sid, body in out:
        if tot + len(body) > cap:
            break
        keep.append((d, sid, body)); tot += len(body)
    return keep


def extract_one(args):
    date, sid, body = args
    raw = ask(SYS_EXTRACT2, f"### SESSION {date} ({sid})\n{body}", 1200)
    return v62.parse_occ(raw)


def run_one(qi):
    q = m.D[qi]
    sess = sessions_of(q)
    occ = []
    for s in sess:
        occ += extract_one(s)
    seen, uniq = set(), []
    for o in occ:
        key = (o["date"], o["quoi"].lower())
        if key in seen:
            continue
        seen.add(key); uniq.append(o)
    occ = uniq
    home = tempfile.mkdtemp(prefix="anima63_")
    env = dict(os.environ, ANIMA_HOME=home)
    reg_txt, count = "", 0
    try:
        jl = Path(home) / "occ.jsonl"
        jl.write_text("\n".join(json.dumps(o, ensure_ascii=False) for o in occ))
        subprocess.run([v62.ANIMA, "registre", "import", str(jl)], env=env, capture_output=True, timeout=60)
        p = subprocess.run([v62.ANIMA, "registre", "--json"], env=env, capture_output=True, timeout=60)
        data = json.loads(p.stdout.decode() or "{}")
        rows = sorted(data.get("occurrences", []), key=lambda o: (o.get("date", ""), o.get("repere", "")))
        count = len(rows)
        reg_txt = "\n".join(
            f"{o.get('date','')} | {o.get('sujet','')} | {o.get('quoi','')} | {o.get('statut','')}" for o in rows
        )
    finally:
        shutil.rmtree(home, ignore_errors=True)
    ans = ask(v62.SYS_ANSWER_CORE,
              f"MEMORY REGISTRY ({count} occurrences):\n{reg_txt}\n\nQuestion: {q['question']}", 80)
    jp = m.JP.prompt_for(q["question_type"], q["question"], str(q.get("answer") or ""), ans)
    o = ask("", jp, 5)
    j = 1 if ("yes" in o.lower() and "no" not in o.lower()) else 0
    return {"qi": qi, "type": q["question_type"], "question": q["question"],
            "gold": str(q.get("answer") or ""), "ans": str(ans)[:300], "j": j,
            "juge_brut": str(o)[:80], "n_occ": count, "n_sess": len(sess)}


def main():
    n = int(sys.argv[1]) if len(sys.argv) > 1 else len(m.D)
    out = open(HERE / "logs_core_v63.jsonl", "w")
    res = []
    with ThreadPoolExecutor(max_workers=16) as ex:
        for i, r in enumerate(ex.map(run_one, range(n)), 1):
            res.append(r)
            out.write(json.dumps(r, ensure_ascii=False) + "\n"); out.flush()
            if i % 25 == 0:
                print(f"{i}/{n} — {sum(x['j'] for x in res)}/{len(res)} = {sum(x['j'] for x in res)/len(res):.3f}", flush=True)
    out.close()
    ok = sum(x["j"] for x in res)
    by = {}
    for x in res:
        d = by.setdefault(x["type"], [0, 0]); d[0] += x["j"]; d[1] += 1
    for k, (a, b) in sorted(by.items()):
        print(f"  {k:26s} {a}/{b} = {a/b:.3f}")
    print(f"v63 INGESTION PAR SESSION : {ok}/{len(res)} = {ok/len(res):.3f} (v62 : 139/500 = 0.278)")
    print("occ moyennes :", round(sum(x["n_occ"] for x in res)/len(res), 1), "· coût :", round(v42.USAGE.get("cost", 0), 4), "$")


if __name__ == "__main__":
    main()

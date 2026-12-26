#!/usr/bin/env python3
"""Contexte de recherche injecté dans la requête : date, 5W1H, ou les deux —
mesure recall@k (sans LLM) sur LongMemEval_S 500, sélecteur b+d0.5 de référence."""
import json, re
from pathlib import Path
from collections import defaultdict
import numpy as np

H = Path(__file__).resolve().parent
D = json.loads((H / "longmemeval_s_cleaned.json").read_text())

src = (H / "bench_v14.py").read_text().split('print("LME 500')[0]
g = {"__file__": str(H / "bench_v14.py"), "__name__": "v14"}
exec(compile(src, "v14", "exec"), g)
prep_lme, bm25_idx = g["prep_lme"], g["bm25_idx"]

from sentence_transformers import SentenceTransformer
EMB = np.load(H / "retrieval_sessions_e5.npy")
IDX = json.loads((H / "retrieval_sessions_index.json").read_text())
qs = {}
for i, (qi, si) in enumerate(IDX):
    qs.setdefault(qi, [i, i])[1] = i + 1
M = SentenceTransformer("intfloat/multilingual-e5-small", device="cpu", local_files_only=True)

W5_RULES = [
    ("when", r"\b(when|what time|what date|how (long|many (days|weeks|months|years|hours)|much time)|how old)\b"),
    ("where", r"\bwhere\b"),
    ("who", r"\bwho(m|se)?\b"),
    ("why", r"\bwhy\b"),
    ("how", r"\bhow\b"),
    ("what", r"\b(what|which)\b"),
]

def w5(q):
    t = q["question"].lower()
    for name, pat in W5_RULES:
        if re.search(pat, t):
            return name
    return "other"

def qdate(q):
    return re.sub(r"\s*\(.*?\)", "", q["question_date"]).strip()[:10].replace("/", "-")

def norm(dd):
    v = np.array(list(dd.values()), float)
    lo, hi = float(v.min()), float(v.max())
    return {k: (x - lo) / (hi - lo + 1e-9) for k, x in dd.items()}

VARIANTS = {
    "base": lambda q: q["question"],
    "date": lambda q: q["question"] + f" (asked on {qdate(q)})",
    "5w": lambda q: q["question"] + f" [{w5(q)} question]",
    "date+5w": lambda q: q["question"] + f" [{w5(q)} question] (asked on {qdate(q)})",
}
VNAME = list(VARIANTS)

# embeddings des requêtes par variante
QE = {}
for vn in VNAME:
    txt = ["query: " + VARIANTS[vn](q) for q in D]
    QE[vn] = np.asarray(M.encode(txt, batch_size=64, normalize_embeddings=True, show_progress_bar=False), float)

res = {vn: defaultdict(lambda: [0.0] * 5) for vn in VNAME}
per = {vn: defaultdict(lambda: [0.0] * 5) for vn in VNAME}
for qi, q in enumerate(D):
    lines, docs, df, n, avgdl = prep_lme(q)
    sids = q["haystack_session_ids"]
    gold = set(q["answer_session_ids"])
    ls = []
    for si, s in enumerate(q["haystack_sessions"]):
        ls += [sids[si]] * len(s)
    sims = EMB[slice(*qs[qi])] @ QE["base"][qi]
    for vn in VNAME:
        qt = VARIANTS[vn](q)
        ii = bm25_idx(docs, df, n, avgdl, qt, 30, expand=5)
        bm = {}
        for pos, i in enumerate(ii):
            if i < len(ls):
                bm.setdefault(ls[i], float(len(ii) - pos))
        bma = {s: bm.get(s, 0.0) for s in sids}
        if vn != "base":
            s2 = EMB[slice(*qs[qi])] @ QE[vn][qi]
            dn = {sids[j]: float(s2[j]) for j in range(min(len(sids), len(s2)))}
        else:
            dn = {sids[j]: float(sims[j]) for j in range(min(len(sids), len(sims)))}
        nb, nd = norm(bma), norm(dn)
        sc = {s: nb[s] + 0.5 * nd[s] for s in sids}
        top = sorted(sids, key=lambda s: -sc[s])
        for k, idx in ((1, 0), (3, 1), (5, 2)):
            hit = 1.0 if any(gold_i in top[:k] for gold_i in gold) else 0.0
            res[vn]["all"][idx] += hit
            per[vn][q["question_type"]][idx] += hit
        res[vn]["all"][3] += 1.0 if all(g in top[:3] for g in gold) else 0.0
        res[vn]["all"][4] += 1.0 if all(g in top[:5] for g in gold) else 0.0
        per[vn][q["question_type"]][3] += 1.0 if all(g in top[:3] for g in gold) else 0.0
        per[vn][q["question_type"]][4] += 1.0 if all(g in top[:5] for g in gold) else 0.0

N = len(D)
print("=== Rappel session — contexte injecté dans la requête (b+d0.5) ===")
out = {"n": N, "variants": {}}
for vn in VNAME:
    a = res[vn]["all"]
    row = {"@1": round(a[0] / N, 3), "@3": round(a[1] / N, 3), "@5": round(a[2] / N, 3),
           "all@3": round(a[3] / N, 3), "all@5": round(a[4] / N, 3)}
    out["variants"][vn] = row
    print(f"  {vn:9s} @1={row['@1']:.3f} @3={row['@3']:.3f} @5={row['@5']:.3f} | all@3={row['all@3']:.3f} all@5={row['all@5']:.3f}")
print("\n--- par type : @3 (base → date → 5w → date+5w) ---")
for t in sorted(per["base"]):
    n_t = sum(1 for q in D if q["question_type"] == t)
    vals = " → ".join(f"{per[vn][t][1] / n_t:.3f}" for vn in VNAME)
    print(f"  {t:26s} n={n_t}  {vals}")
out["per_type"] = {t: {vn: round(per[vn][t][1] / sum(1 for q in D if q["question_type"] == t), 3) for vn in VNAME} for t in per["base"]}

# distribution 5W des questions, et 5W par type
dist = defaultdict(int)
for q in D:
    dist[w5(q)] += 1
print("\n--- 5W des questions (règle sur le mot interrogatif) ---")
print("  ", dict(sorted(dist.items(), key=lambda x: -x[1])))
out["w5_dist"] = dict(dist)
out["w5_by_type"] = {t: dict(sorted(defaultdict(int, {w5(q): 0 for q in D}).items())) for t in []}
bt = {}
for q in D:
    bt.setdefault(q["question_type"], defaultdict(int))[w5(q)] += 1
out["w5_by_type"] = {t: dict(v) for t, v in bt.items()}
print("--- 5W par type ---")
for t, v in bt.items():
    print(f"  {t:26s} " + " ".join(f"{k}:{c}" for k, c in sorted(v.items(), key=lambda x: -x[1])))
(H / "query_context_resultats.json").write_text(json.dumps(out, indent=1))
print("fini")

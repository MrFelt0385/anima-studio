import json, re, numpy as np
from pathlib import Path
from collections import defaultdict

H = Path(__file__).resolve().parent
D = json.loads((H / "longmemeval_s_cleaned.json").read_text())
EMB = np.load(H / "retrieval_sessions_e5.npy")
IDX = json.loads((H / "retrieval_sessions_index.json").read_text())
from sentence_transformers import SentenceTransformer
M = SentenceTransformer("intfloat/multilingual-e5-small", device="cpu", local_files_only=True)
QE = np.asarray(M.encode(["query: " + q["question"] for q in D], batch_size=64,
                         normalize_embeddings=True, show_progress_bar=False), float)
qs = {}
for i, (qi, si) in enumerate(IDX):
    qs.setdefault(qi, [i, i])[1] = i + 1

src = (H / "bench_v14.py").read_text()
pre = src.split('print("LME 500')[0]
g = {"__file__": str(H / "bench_v14.py"), "__name__": "v14"}
exec(compile(pre, "v14", "exec"), g)
bm25_idx = g["bm25_idx"]; prep_lme = g["prep_lme"]; tok = g["tok"]

rows = json.loads((H / "bench_v34_s_sel5_t_resultats.json").read_text())["rows"]
by = defaultdict(list)
for qi, q in enumerate(D):
    by[q["question_type"]].append(qi)
offs = {}; c = 0
for t in sorted(by):
    offs[t] = c; c += len(by[t])
row_index = {}
for t in sorted(by):
    for pos, qi in enumerate(by[t]):
        row_index[qi] = offs[t] + pos

def norm(d):
    lo, hi = min(d.values()), max(d.values())
    return {k: (x - lo) / (hi - lo + 1e-9) for k, x in d.items()}

base_cov = {1: 0, 3: 0, 5: 0, 8: 0}
const_cov = {3: 0, 5: 0}
deltas = [0.0, 0.02, 0.05, 0.1, 0.15, 0.2, 0.3]
adk = {d: {"k": [], "cov": []} for d in deltas}
abs_j = []
n = 0

for qi, q in enumerate(D):
    lines, docs, df, nn, avgdl = prep_lme(q)
    sids = q["haystack_session_ids"]; gold = set(q["answer_session_ids"])
    ii = bm25_idx(docs, df, nn, avgdl, q["question"], 30, expand=5)
    ls = []
    for si, s in enumerate(q["haystack_sessions"]):
        ls += [sids[si]] * len(s)
    bm = {}
    for pos, i in enumerate(ii):
        if i < len(ls):
            bm.setdefault(ls[i], float(len(ii) - pos))
    bma = {s: bm.get(s, 0.0) for s in sids}
    sims = EMB[slice(*qs[qi])] @ QE[qi]
    dn = {sids[j]: float(sims[j]) for j in range(min(len(sids), len(sims)))}
    nb, nd = norm(bma), norm(dn)
    sc = {s: nb.get(s, 0.0) + 0.5 * nd.get(s, 0.0) for s in sids}
    order = sorted(sids, key=lambda s: -sc[s])
    n += 1
    for k in base_cov:
        base_cov[k] += 1 if all(x in order[:k] for x in gold) else 0

    vals = np.array([sc[s] for s in sids])
    top = vals.max()
    for d in deltas:
        ksel = int((vals >= top - d).sum())
        ksel = max(1, min(8, ksel))
        adk[d]["k"].append(ksel)
        adk[d]["cov"].append(1 if all(x in order[:ksel] for x in gold) else 0)

    # constellation : top1 + voisins lexicaux (Jaccard) du top10
    t10 = order[:10]
    toks = {}
    for s in t10:
        si = sids.index(s)
        text = "\n".join((t.get("content") or "") for t in q["haystack_sessions"][si])
        toks[s] = set(tok(text))
    t1 = toks[t10[0]]
    sim = {s: len(t1 & toks[s]) / max(1, len(t1 | toks[s])) for s in t10[1:]}
    cand = [t10[0]] + sorted(t10[1:], key=lambda s: -sim[s])
    for k in const_cov:
        const_cov[k] += 1 if all(x in cand[:k] for x in gold) else 0

    if q["question_id"].endswith("_abs"):
        abs_j.append(rows[row_index[qi]]["j"])

print("== H5 constellation vs base (all-gold coverage) ==")
for k in (3, 5):
    print(f"  k={k} : base {base_cov[k]/n:.3f}  constellation(top1+voisins) {const_cov[k]/n:.3f}")
print("== H6 k adaptatif (seuil delta sur score top1) ==")
for d in deltas:
    print(f"  delta {d:.2f} : k moyen {np.mean(adk[d]['k']):.2f} · all-gold {np.mean(adk[d]['cov']):.3f}")
print("== H7 porte d'abstention ==")
print(f"  _abs n={len(abs_j)} · justes SEL5+T : {sum(abs_j)} ({np.mean(abs_j):.2f})")
import json as _j
print("  base all-gold top5 =", round(base_cov[5]/n,3))

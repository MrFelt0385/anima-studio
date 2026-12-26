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
bm25_idx = g["bm25_idx"]; prep_lme = g["prep_lme"]

W5 = [("when", r"\b(when|what time|what date|how long ago|how many (days|weeks|months|years|hours))\b"),
      ("where", r"\bwhere\b"), ("who", r"\bwho(m|se)?\b"), ("why", r"\bwhy\b"),
      ("how", r"\bhow\b"), ("what", r"\b(what|which)\b")]
def w5(q):
    t = q["question"].lower()
    for n, p in W5:
        if re.search(p, t):
            return n
    return "other"

st = defaultdict(lambda: [0, 0, 0, 0])
for qi, q in enumerate(D):
    lines, docs, df, n, avgdl = prep_lme(q)
    sids = q["haystack_session_ids"]; gold = set(q["answer_session_ids"])
    ii = bm25_idx(docs, df, n, avgdl, q["question"], 30, expand=5)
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
    norm = lambda d: {k: (x - min(d.values())) / (max(d.values()) - min(d.values()) + 1e-9) for k, x in d.items()}
    nb, nd = norm(bma), norm(dn)
    sc = {s: nb[s] + 0.5 * nd[s] for s in sids}
    top = sorted(sids, key=lambda s: -sc[s])
    v = st[w5(q)]
    v[0] += 1
    for i, k in enumerate((1, 3, 5)):
        v[i + 1] += 1 if any(x in top[:k] for x in gold) else 0

tot = sum(v[0] for v in st.values())
print("5W (mot interrogatif) — recall@k sur gold, sélecteur b+d0.5")
for t, v in sorted(st.items(), key=lambda x: -x[1][0]):
    print(f"  {t:7s} n={v[0]:3d}  @1={v[1]/v[0]:.2f} @3={v[2]/v[0]:.2f} @5={v[3]/v[0]:.2f}")
print(f"  GLOBAL  n={tot}")

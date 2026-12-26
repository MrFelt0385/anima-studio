#!/usr/bin/env python3
"""Étage 0 : le sélecteur b+d0.5 avec un BM25 à n-grammes de caractères (mots + char4)
fait-il mieux que le BM25 mots ? Mesure : recall@1/@3 session, LongMemEval_S 500, sans LLM."""
import json, math, re, datetime as dt
from pathlib import Path
from collections import defaultdict, Counter
import numpy as np

HERE = Path(__file__).resolve().parent
src = (HERE / "bench_v14.py").read_text()
pre = src.split('print("LME 500')[0]
g = {"__file__": str(HERE / "bench_v14.py"), "__name__": "v14"}
exec(compile(pre, "v14", "exec"), g)
tok = g["tok"]; bm25_idx = g["bm25_idx"]; prep_lme = g["prep_lme"]

D = json.loads((HERE / "longmemeval_s_cleaned.json").read_text())
E = np.load(HERE / "retrieval_sessions_e5.npy")
index = json.loads((HERE / "retrieval_sessions_index.json").read_text())
from sentence_transformers import SentenceTransformer
model = SentenceTransformer("intfloat/multilingual-e5-small", device="cpu", local_files_only=True)
q_emb = np.asarray(model.encode(["query: " + q["question"] for q in D],
                                batch_size=64, normalize_embeddings=True,
                                show_progress_bar=False), dtype="float32")

q_slices = {}
for i, (qi, si) in enumerate(index):
    q_slices.setdefault(qi, [i, i])[1] = i + 1


def char4(w):
    w = "^" + w + "$"
    return [w[i:i + 4] for i in range(max(0, len(w) - 3))]


def tok_combo(s):
    ws = tok(s)
    return ws + [ng for w in ws for ng in char4(w)]


def bm25_t(docs, df, n, avgdl, qt, k=30, expand=5):
    qt = list(dict.fromkeys(qt))

    def score(terms):
        sc = []
        for i, c in enumerate(docs):
            s = 0.0
            dl = sum(c.values())
            for t in terms:
                f = c.get(t, 0)
                if f:
                    s += math.log(1 + (n - df[t] + 0.5) / (df[t] + 0.5)) * f * 2.2 / (
                        f + 1.2 * (1 - 0.75 + 0.75 * dl / max(1, avgdl)))
            sc.append((s, i))
        sc.sort(reverse=True)
        return sc

    sc = score(qt)
    if expand:
        add = []
        for s, i in sc[:3]:
            if s <= 0:
                break
            for w, cnt in docs[i].items():
                if w not in qt and w not in add and df[w] <= 0.15 * n and len(w) > 3 and not w.isdigit():
                    add.append((w, cnt))
        add.sort(key=lambda x: -x[1] * math.log(1 + n / max(1, df[x[0]])))
        sc = score(qt + [w for w, _ in add[:expand]])
    return [i for s, i in sc[:k] if s > 0]


def rank_of(scores):
    return [s for s, _ in sorted(scores.items(), key=lambda x: (-x[1], x[0]))]


def norm(dd):
    v = np.array(list(dd.values()), dtype=float)
    lo, hi = v.min(), v.max()
    return {k: (x - lo) / (hi - lo + 1e-9) for k, x in dd.items()}


KS = (1, 3)
res = defaultdict(lambda: defaultdict(list))
cov = defaultdict(lambda: defaultdict(list))  # all-gold couvert dans le top-k
t0 = __import__("time").time()
for qi, q in enumerate(D):
    sids = q["haystack_session_ids"]
    gold = set(q["answer_session_ids"])
    lines, docs0, df0, n0, avg0 = prep_lme(q)
    line_sess = []
    for si, s in enumerate(q["haystack_sessions"]):
        line_sess += [sids[si]] * len(s)
    dense = {}
    sl = slice(*q_slices[qi])
    sims = E[sl] @ q_emb[qi]
    for j in range(len(sids)):
        if j < len(sims):
            dense[sids[j]] = float(sims[j])
    # BM25 mots et BM25 combo
    for vname in ("uni", "combo"):
        if vname == "uni":
            docs, df, n, avgdl = docs0, df0, n0, avg0
            ii = bm25_idx(docs, df, n, avgdl, q["question"], 30, expand=5)
        else:
            docs = [Counter(tok_combo(l)) for l in lines]
            df = Counter()
            for d in docs:
                df.update(d.keys())
            n = len(docs)
            avgdl = sum(sum(d.values()) for d in docs) / max(1, n)
            ii = bm25_t(docs, df, n, avgdl, tok_combo(q["question"]), 30, expand=5)
        bm = {}
        for pos, i in enumerate(ii):
            if i < len(line_sess):
                bm.setdefault(line_sess[i], float(len(ii) - pos))
        bm_all = {s: bm.get(s, 0.0) for s in sids}
        nb, nd = norm(bm_all), norm(dense)
        bd = {s: nb[s] + 0.5 * nd[s] for s in sids}
        for name, sc in ((f"bm25_{vname}", bm_all), (f"b+d0.5_{vname}", bd)):
            rk = rank_of(sc)
            for k in KS:
                res[name][k].append(1.0 if any(s in gold for s in rk[:k]) else 0.0)
            for k in (1, 3, 5):
                cov[name][k].append(1.0 if gold and all(s in rk[:k] for s in gold) else 0.0)
    if (qi + 1) % 100 == 0:
        print(f"… {qi+1}/500 ({__import__('time').time()-t0:.0f}s)", flush=True)

print("=== Sélecteur : BM25 mots vs BM25+char4 — LongMemEval_S 500 ===")
for name in ("bm25_uni", "bm25_combo", "b+d0.5_uni", "b+d0.5_combo"):
    print(f"  {name:14s} @1={np.mean(res[name][1]):.3f} @3={np.mean(res[name][3]):.3f} | all-gold top1={np.mean(cov[name][1]):.3f} top3={np.mean(cov[name][3]):.3f} top5={np.mean(cov[name][5]):.3f}")
(HERE / "ngram_selector_resultats.json").write_text(json.dumps(
    {n: {str(k): round(float(np.mean(res[n][k])), 4) for k in KS}
     for n in ("bm25_uni", "bm25_combo", "b+d0.5_uni", "b+d0.5_combo")}, indent=1))
print("fini")

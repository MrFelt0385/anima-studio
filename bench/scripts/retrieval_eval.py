#!/usr/bin/env python3
"""Évaluation de la RECHERCHE seule sur LongMemEval_S (500 q, haystack complet).

Mesure la recall@k session (au moins une session-réponse dans le top-k) pour :
  - BM25 sur les lignes (comme le pipeline v34 : top-k lignes -> sessions)
  - Dense : embeddings locaux intfloat/multilingual-e5-small, une session = un doc
  - Hybride : RRF (k=60) entre le classement BM25-sessions (score max ligne) et la dense
Aucun appel LLM. Usage : python3 retrieval_eval.py
Écrit retrieval_eval_resultats.json + retrieval_eval_sortie.txt
"""
import json, sys, math, time
from pathlib import Path
from collections import defaultdict, Counter

HERE = Path(__file__).resolve().parent
src = (HERE / "bench_v14.py").read_text()
pre = src.split('print("LME 500')[0]
g = {"__file__": str(HERE / "bench_v14.py"), "__name__": "v14"}
exec(compile(pre, "v14", "exec"), g)
tok = g["tok"]; bm25_idx = g["bm25_idx"]; prep_lme = g["prep_lme"]

S_FILE = HERE / "longmemeval_s_cleaned.json"
D = json.loads(S_FILE.read_text())
KS = [1, 3, 6, 9, 18]

# ---------- embeddings ----------
import numpy as np
EMB = HERE / "retrieval_sessions_e5.npy"
idxs = HERE / "retrieval_sessions_index.json"
if EMB.exists() and idxs.exists():
    embeddings = np.load(EMB)
    index = json.loads(idxs.read_text())
    print("embeddings en cache", embeddings.shape, flush=True)
else:
    from sentence_transformers import SentenceTransformer
    model = SentenceTransformer("intfloat/multilingual-e5-small", device="cpu", local_files_only=True)
    texts, index = [], []
    for qi, q in enumerate(D):
        for si, sess in enumerate(q["haystack_sessions"]):
            date = (q["haystack_dates"][si] if si < len(q["haystack_dates"]) else "")
            t = date + "\n" + "\n".join(f"{x.get('role','?')}: {(x.get('content') or '')}" for x in sess)
            texts.append("passage: " + t[:1000])
            index.append([qi, si])
    t0 = time.time()
    parts = []
    for a in range(0, len(texts), 4000):
        parts.append(model.encode(texts[a:a+4000], batch_size=128, normalize_embeddings=True, show_progress_bar=False))
        print(f"  emb {min(a+4000, len(texts))}/{len(texts)} ({time.time()-t0:.0f}s)", flush=True)
    embeddings = np.asarray(np.vstack(parts), dtype="float32")
    print(f"embed {len(texts)} sessions en {time.time()-t0:.0f}s", flush=True)
    np.save(EMB, embeddings)
    idxs.write_text(json.dumps(index))

# ---------- index par question ----------
q_slices = {}
for i, (qi, si) in enumerate(index):
    if qi not in q_slices: q_slices[qi] = [i, i]
    q_slices[qi][1] = i + 1

# ---------- requêtes (dense) ----------
from sentence_transformers import SentenceTransformer
model = SentenceTransformer("intfloat/multilingual-e5-small", device="cpu", local_files_only=True)
queries = [q["question"] for q in D]
q_emb = model.encode(["query: " + x for x in queries], batch_size=64, normalize_embeddings=True, show_progress_bar=False)
q_emb = np.asarray(q_emb, dtype="float32")

def rrf(rankings, k=60):
    sc = defaultdict(float)
    for r in rankings:
        for pos, s in enumerate(r):
            sc[s] += 1.0 / (k + pos + 1)
    return [s for s, _ in sorted(sc.items(), key=lambda x: -x[1])]

def recall_at(rank, gold, k):
    return 1.0 if any(s in gold for s in rank[:k]) else 0.0

res = {name: {k: [] for k in KS} for name in ("bm25_lignes", "dense_sessions", "hybride_rrf")}
per_type = defaultdict(lambda: {name: {k: [] for k in KS} for name in res})
t0 = time.time()
for qi, q in enumerate(D):
    sids = q.get("haystack_session_ids") or [str(i) for i in range(len(q["haystack_sessions"]))]
    gold = set(str(x) for x in (q.get("answer_session_ids") or []))
    lines, docs, df, n, avgdl = prep_lme(q)
    # BM25 lignes -> sessions
    ii = bm25_idx(docs, df, n, avgdl, q["question"], 30, expand=5)
    # mapping ligne -> session
    line_sess, a = [], 0
    for si, sess in enumerate(q["haystack_sessions"]):
        line_sess += [sids[si]] * len(sess)
    bm25_rank = []
    for i in ii:
        if i < len(line_sess) and line_sess[i] not in bm25_rank:
            bm25_rank.append(line_sess[i])
    # dense
    sl = slice(*q_slices[qi])
    sims = embeddings[sl] @ q_emb[qi]
    order = list(np.argsort(-sims))
    dense_rank = [sids[j] for j in order if j < len(sids)]
    # hybride RRF : rang BM25-session (score max ligne) + rang dense
    bm25_sess_scores = {}
    for pos, i in enumerate(ii):
        if i < len(line_sess):
            s = line_sess[i]
            bm25_sess_scores.setdefault(s, pos)
    bm25_sess_rank = [s for s, _ in sorted(bm25_sess_scores.items(), key=lambda x: x[1])]
    href = rrf([bm25_sess_rank, dense_rank])
    for name, rank in (("bm25_lignes", bm25_rank), ("dense_sessions", dense_rank), ("hybride_rrf", href)):
        for k in KS:
            v = recall_at(rank, gold, k)
            res[name][k].append(v)
            per_type[q["question_type"]][name][k].append(v)

out = {"n": len(D), "ks": KS, "global": {}, "per_type": {}}
print(f"=== Recall@k session — LongMemEval_S 500 (haystack complet) — {time.time()-t0:.0f}s ===")
for name in res:
    out["global"][name] = {k: round(float(np.mean(res[name][k])), 3) for k in KS}
    print(f"  {name:16s} " + " ".join(f"@{k}={np.mean(res[name][k]):.3f}" for k in KS))
print("--- par type (recall@3 / @6) ---")
for t in sorted(per_type):
    row = {}
    for name in res:
        row[name] = {k: round(float(np.mean(per_type[t][name][k])), 3) for k in (3, 6)}
        print(f"  {t:26s} {name:15s} @3={np.mean(per_type[t][name][3]):.3f} @6={np.mean(per_type[t][name][6]):.3f}  (n={len(per_type[t][name][3])})")
    out["per_type"][t] = row
(HERE / "retrieval_eval_resultats.json").write_text(json.dumps(out, ensure_ascii=False, indent=1))
(HERE / "retrieval_eval_sortie.txt").write_text(json.dumps(out["global"], ensure_ascii=False) + "\n")
print("fini", flush=True)

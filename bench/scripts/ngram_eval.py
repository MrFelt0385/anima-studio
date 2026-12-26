#!/usr/bin/env python3
"""Étage 0 gratuit : les n-grammes changent-ils la recherche de lignes sur LongMemEval_S ?

Variantes (même BM25, même top-k=30+sac de mots, même mapping ligne->session) :
  - uni    : mots (référence = BM25 actuel)
  - char4  : n-grammes de caractères (4-grammes, mots pavés ^…$)
  - combo  : mots + char4
  - bigram : mots + bigrammes de mots
Mesure : recall@k session (au moins une session-réponse dans le top-k). Aucun appel LLM.
"""
import json, math, time
from pathlib import Path
from collections import Counter, defaultdict

HERE = Path(__file__).resolve().parent
src = (HERE / "bench_v14.py").read_text()
pre = src.split('print("LME 500')[0]
g = {"__file__": str(HERE / "bench_v14.py"), "__name__": "v14"}
exec(compile(pre, "v14", "exec"), g)
tok = g["tok"]; prep_lme = g["prep_lme"]

D = json.loads((HERE / "longmemeval_s_cleaned.json").read_text())
KS = [1, 3, 6, 9, 18]
NMAX = int(__import__("sys").argv[1]) if len(__import__("sys").argv) > 1 else len(D)


def char4(w):
    w = "^" + w + "$"
    return [w[i:i + 4] for i in range(max(0, len(w) - 3))]


def tok_char4(s):
    return [ng for w in tok(s) for ng in char4(w)]


def tok_combo(s):
    ws = tok(s)
    return ws + [ng for w in ws for ng in char4(w)]


def tok_bigram(s):
    ws = tok(s)
    return ws + [ws[i] + "_" + ws[i + 1] for i in range(len(ws) - 1)]


VARIANTS = {"uni": tok, "char4": tok_char4, "combo": tok_combo, "bigram": tok_bigram}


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


res = {v: {k: [] for k in KS} for v in VARIANTS}
t0 = time.time()
for qi, q in enumerate(D[:NMAX]):
    lines, docs0, df0, n0, avg0 = prep_lme(q)
    sids = q.get("haystack_session_ids") or [str(i) for i in range(len(q["haystack_sessions"]))]
    gold = set(str(x) for x in (q.get("answer_session_ids") or []))
    line_sess = []
    for si, sess in enumerate(q["haystack_sessions"]):
        line_sess += [sids[si]] * len(sess)
    for vname, tf in VARIANTS.items():
        if vname == "uni":
            docs, df, n, avgdl = docs0, df0, n0, avg0
        else:
            docs = [Counter(tf(l)) for l in lines]
            df = Counter()
            for d in docs:
                df.update(d.keys())
            n = len(docs)
            avgdl = sum(sum(d.values()) for d in docs) / max(1, n)
        ii = bm25_t(docs, df, n, avgdl, tf(q["question"]), 30, expand=5)
        rank = []
        for i in ii:
            if i < len(line_sess) and line_sess[i] not in rank:
                rank.append(line_sess[i])
        for k in KS:
            res[vname][k].append(1.0 if any(s in gold for s in rank[:k]) else 0.0)
    if (qi + 1) % 50 == 0:
        print(f"… {qi+1}/{NMAX} ({time.time()-t0:.0f}s)", flush=True)

print(f"=== Recall@k session — n-grammes vs mots (BM25 lignes, top30+expand5, n={NMAX}, {time.time()-t0:.0f}s) ===")
for v in VARIANTS:
    print(f"  {v:8s} " + " ".join(f"@{k}={sum(res[v][k])/len(res[v][k]):.3f}" for k in KS))
(HERE / "ngram_eval_resultats.json").write_text(json.dumps(
    {v: {str(k): round(sum(res[v][k]) / len(res[v][k]), 4) for k in KS} for v in VARIANTS}, indent=1))
print("fini", flush=True)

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
for q in D: by[q["question_type"]].append(q)
sample = []
for t in sorted(by): sample += by[t][:500]
assert len(sample) == len(rows)
idx_in_sample = {id(q): i for i, q in enumerate(sample)}

NUM = re.compile(r"\d+")
WS = (0, 2, 5, 10, 20)

win_hit = {w: 0 for w in WS}          # fenêtre autour du meilleur ligne couvre un indice
full_hit = 0                          # texte intégral de la session (base)
n_eval = 0                            # questions avec au moins une session-réponse dans top5
cov5 = 0; cov3 = 0; cov1 = 0
cond_acc = defaultdict(lambda: [0, 0])  # (type, covered5) -> [justes, n]
stat_type = defaultdict(lambda: [0, 0])  # window hit par type (w=10)
win_chars = {w: [] for w in WS}; full_chars = []; line_lens = []

for qi, q in enumerate(D):
    lines, docs, df, n, avgdl = prep_lme(q)
    line_lens.extend(len(l) for l in lines)
    sids = q["haystack_session_ids"]; gold = set(q["answer_session_ids"])
    ii = bm25_idx(docs, df, n, avgdl, q["question"], 30, expand=5)

    ls = []; offs = {}; a = 0
    for si, s in enumerate(q["haystack_sessions"]):
        ls += [sids[si]] * len(s); offs[sids[si]] = (a, a + len(s)); a += len(s)

    bm = {}
    for pos, i in enumerate(ii):
        if i < len(ls): bm.setdefault(ls[i], float(len(ii) - pos))
    bma = {s: bm.get(s, 0.0) for s in sids}
    sims = EMB[slice(*qs[qi])] @ QE[qi]
    dn = {sids[j]: float(sims[j]) for j in range(min(len(sids), len(sims)))}
    norm = lambda d: {k: (x - min(d.values())) / (max(d.values()) - min(d.values()) + 1e-9) for k, x in d.items()}
    nb, nd = norm(bma), norm(dn)
    sc = {s: nb[s] + 0.5 * nd[s] for s in sids}
    top = sorted(sids, key=lambda s: -sc[s])

    cov1 += 1 if any(x in top[:1] for x in gold) else 0
    cov3 += 1 if any(x in top[:3] for x in gold) else 0
    cov5 += 1 if any(x in top[:5] for x in gold) else 0
    all5 = all(x in top[:5] for x in gold)
    kkey = (q["question_type"], all5)
    cond_acc[kkey][0] += rows[idx_in_sample[id(q)]]["j"]; cond_acc[kkey][1] += 1

    # indices (lignes) des sessions-réponse présentes dans le top5
    gs5 = [s for s in top[:5] if s in gold]
    if not gs5: continue

    ans = str(q.get("answer") or "")
    at = set(tok(ans)) | set(NUM.findall(ans))
    # lignes-indices (dans la session-réponse) qui partagent au moins un jeton avec la réponse
    clue = {}
    for s in gs5:
        a0, a1 = offs[s]
        clue[s] = [i for i in range(a0, a1) if at & (set(tok(lines[i])) | set(NUM.findall(lines[i])))]
        if not clue[s]: clue[s] = None
    if all(v is None for v in clue.values()): continue
    n_eval += 1

    # meilleure ligne BM25 de chaque session-réponse sélectionnée
    anchor = {}
    for i in ii:
        if i < len(ls):
            s = ls[i]
            if s in gs5 and s not in anchor: anchor[s] = i
    hit = {w: False for w in WS}
    for s, cl in clue.items():
        if cl is None: continue
        if s in anchor:
            for w in WS:
                a0, a1 = offs[s]
                lo, hi = max(a0, anchor[s] - w), min(a1 - 1, anchor[s] + w)
                if any(lo <= c <= hi for c in cl): hit[w] = True
        # texte intégral
        if any(True for c in cl): full_hit += 0  # noop
    for w in WS:
        if hit[w]: win_hit[w] += 1
    stat_type[q["question_type"]][0] += 1 if hit[10] else 0
    stat_type[q["question_type"]][1] += 1

# coûts en caractères
full_chars = []
for qi, q in enumerate(D):
    lines, docs, df, n, avgdl = prep_lme(q)
    # approx déjà calculée via lignes: on refait simple sur sessions
    for s in q["haystack_sessions"]:
        c = sum(len(t.get("content") or "") for t in s)
        full_chars.append(c)

print("== ÉTAGE 0 — sans modèle ==")
print(f"couverture (au moins une session-réponse) top1 {cov1/500:.3f} · top3 {cov3/500:.3f} · top5 {cov5/500:.3f} · all5 {sum(1 for (t,c),v in cond_acc.items() if c for v in [0]) and ''}")
# all5 global
all5g = sum(v[1] for (t,c),v in cond_acc.items() if c)/500
print(f"all-gold top5 : {all5g:.3f}")
print()
print("== Fenêtres ±w autour de la meilleure ligne BM25 (session-réponse dans top5) ==")
print(f"n={n_eval} questions avec indice")
for w in WS:
    print(f"  ±{w:2d} : {win_hit[w]/max(1,n_eval):.3f}")
print("  par type (±10) :", {t: round(v[0]/v[1],2) for t,v in stat_type.items()})
print()
print("== Justesse conditionnelle (SEL5+T) selon all-gold top5 ==")
for (t, c), v in sorted(cond_acc.items()):
    print(f"  {t:26s} all5={c} n={v[1]:3d} acc={v[0]/v[1]:.2f}")
print()
print("== Sessions " + str(len(full_chars)) + " — chars pleins : médiane", int(np.median(full_chars)), " moyenne", int(np.mean(full_chars)))
ml = np.median(line_lens)
for w in WS:
    print(f"  fenêtre ±{w} ~ {int(ml*(2*w+1))} chars ({100*ml*(2*w+1)/np.median(full_chars):.0f}% d une session)")
ns = sum(1 for q in D if "_abs" in str(q.get("question_id","")))
print()
print("questions _abs (sans réponse) :", ns)

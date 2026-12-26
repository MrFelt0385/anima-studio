#!/usr/bin/env python3
"""Analyse appariée de l'expérience E2 (SQL agent) contre SEL5+T (base 500).

Le bras de base est bench_v34_s_sel5_t_resultats.json (500 questions, ordre par type puis
d'index dans le type) ; l'échantillon E2 est 20/type seed 42 ; l'appariement se fait par l'index
global de la question (champ qi), comme analyse_t_ng.py.
"""
import json
from pathlib import Path
from collections import defaultdict

H = Path(__file__).resolve().parent
D = json.loads((H / "longmemeval_s_cleaned.json").read_text())
base = json.loads((H / "bench_v34_s_sel5_t_resultats.json").read_text())["rows"]
win = json.loads((H / "bench_v35_sql_agent_resultats.json").read_text())["rows"]

by = defaultdict(list)
for qi, q in enumerate(D):
    by[q["question_type"]].append(qi)
offs, c = {}, 0
for t in sorted(by):
    offs[t] = c
    c += len(by[t])
pos_in = {qi: i for t in by for i, qi in enumerate(by[t])}


def base_j(qi):
    t = D[qi]["question_type"]
    return base[offs[t] + pos_in[qi]]["j"]


paired = [(r["qi"], D[r["qi"]]["question_type"], base_j(r["qi"]), r["j"], r.get("n_sql", 0)) for r in win]
n = len(paired)
b1w1 = sum(1 for _, _, b, w, _ in paired if b == 1 and w == 1)
b0w1 = sum(1 for _, _, b, w, _ in paired if b == 0 and w == 1)
b1w0 = sum(1 for _, _, b, w, _ in paired if b == 1 and w == 0)
b0w0 = sum(1 for _, _, b, w, _ in paired if b == 0 and w == 0)
acc_base = (b1w1 + b1w0) / n
acc_win = (b1w1 + b0w1) / n
print("== E2 SQL agent — apparié SEL5+T (n=%d) ==" % n)
print("base  : %.3f (%d/%d)" % (acc_base, b1w1 + b1w0, n))
print("agent : %.3f (%d/%d)" % (acc_win, b1w1 + b0w1, n))
print("delta : %+.1f pts ; 0→1 : %d ; 1→0 : %d ; 1→1 : %d ; 0→0 : %d" % (100 * (acc_win - acc_base), b0w1, b1w0, b1w1, b0w0))
if b0w1 + b1w0 > 0:
    try:
        from scipy.stats import binomtest
        print("McNemar exact p = %.3f" % binomtest(b0w1, b0w1 + b1w0, 0.5).pvalue)
    except Exception as e:  # noqa: BLE001
        print("p non calculable:", e)
print("SQL/appel moyen : %.1f" % (sum(x[4] for x in paired) / n))
per = defaultdict(lambda: [0, 0, 0])
for _, t, b, w, _ in paired:
    v = per[t]
    v[0] += 1
    v[1] += b
    v[2] += w
print("-- par type --")
for t, v in sorted(per.items()):
    print(f"  {t:26s} n={v[0]:2d}  base {v[1]/v[0]:.2f}  agent {v[2]/v[0]:.2f}  delta {v[2]/v[0]-v[1]/v[0]:+.2f}")

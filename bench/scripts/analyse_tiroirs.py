import json, sys
from pathlib import Path
from collections import defaultdict

H = Path(__file__).resolve().parent
D = json.loads((H / "longmemeval_s_cleaned.json").read_text())
base = json.loads((H / "bench_v34_s_sel5_t_resultats.json").read_text())["rows"]
win = json.loads((H / "bench_v34_s_sel5_tiroirs_resultats.json").read_text())["rows"]

by = defaultdict(list)
for qi, q in enumerate(D): by[q["question_type"]].append(qi)
offs = {}; c = 0
for t in sorted(by): offs[t] = c; c += len(by[t])
pos_in = {qi: i for t in by for i, qi in enumerate(by[t])}

def base_j(qi):
    t = D[qi]["question_type"]
    return base[offs[t] + pos_in[qi]]["j"]

paired = [(qi, D[qi]["question_type"], base_j(qi), r["j"]) for r in win for qi in [r["qi"]]]
n = len(paired)
b1w1 = sum(1 for _, _, b, w in paired if b == 1 and w == 1)
b0w1 = sum(1 for _, _, b, w in paired if b == 0 and w == 1)
b1w0 = sum(1 for _, _, b, w in paired if b == 1 and w == 0)
b0w0 = sum(1 for _, _, b, w in paired if b == 0 and w == 0)
acc_base = (b1w1 + b1w0) / n
acc_win = (b1w1 + b0w1) / n
print("== H5 tiroirsellation — apparié SEL5+T (n=%d) ==" % n)
print("base  : %.3f (%d/%d)" % (acc_base, b1w1 + b1w0, n))
print("win   : %.3f (%d/%d)" % (acc_win, b1w1 + b0w1, n))
print("delta : %+.3f ; 0→1 : %d ; 1→0 : %d ; 1→1 : %d ; 0→0 : %d" % (acc_win - acc_base, b0w1, b1w0, b1w1, b0w0))
if b0w1 + b1w0 > 0:
    try:
        from scipy.stats import binomtest
        p = binomtest(b0w1, b0w1 + b1w0, 0.5).pvalue
        print("McNemar exact p = %.3f" % p)
    except Exception as e:
        print("p non calculable:", e)

per = defaultdict(lambda: [0, 0, 0])
for _, t, b, w in paired:
    v = per[t]; v[0] += 1; v[1] += b; v[2] += w
print("-- par type --")
for t, v in sorted(per.items()):
    print(f"  {t:26s} n={v[0]:2d}  base {v[1]/v[0]:.2f}  fenetre {v[2]/v[0]:.2f}  delta {v[2]/v[0]-v[1]/v[0]:+.2f}")

reads = [r.get("reads", 0) for r in win]
toks = [r.get("tok", 0) for r in win]
print("reads moyen %.2f · médian %d · tokens boucle moyen %d/q · total %.2f M" % (sum(reads)/len(reads), sorted(reads)[len(reads)//2], sum(toks)/len(toks), sum(toks)/1e6))

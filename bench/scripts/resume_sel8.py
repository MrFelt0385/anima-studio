import json, importlib, sys
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
m = importlib.import_module("bench_v34_s_sel8_t")

D = m.D
by = defaultdict(list)
for q in D:
    by[q["question_type"]].append(q)
sample = []
for t in sorted(by):
    sample += by[t][:500]

old = json.loads((HERE / "bench_v34_s_sel8_t_resultats.json").read_text())["rows"]
START = 325
assert len(old) == 500
todo = sample[START:]
print("reprise de", len(todo), "questions (325..499)", flush=True)
out = []
with ThreadPoolExecutor(max_workers=8) as ex:
    for i, r in enumerate(ex.map(m.run_lme, todo), 1):
        out.append(r)
        if i % 10 == 0:
            print(f"… {i}/{len(todo)}", flush=True)

rows = old[:START] + out
per = defaultdict(list)
for r in rows:
    per[r["type"]].append(r["j"])
glob = sum(r["j"] for r in rows) / len(rows)
lines = ["=== ANIMA v34-FULL — LongMemEval S — échantillon 500 (reprise 325..499) ==="]
for c in sorted(per):
    lines.append(f"  {c:28s} {sum(per[c])/len(per[c]):.2f} (n={len(per[c])})")
lines.append(f"  GLOBAL : {glob:.3f} ({sum(r['j'] for r in rows)}/{len(rows)})")
txt = "\n".join(lines)
(HERE / "bench_v34_s_sel8_t_sortie.txt").write_text(txt + "\n")
(HERE / "bench_v34_s_sel8_t_resultats.json").write_text(json.dumps({"n": 500, "per_type": 500, "global": glob, "rows": rows}, ensure_ascii=False))
print(txt)

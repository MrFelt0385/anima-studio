#!/usr/bin/env python3
"""v90 — SYS_COMPTE sur 60 réussites de comptage du v82 tirées au sort (graine 2) : mesurer les PERTES avant de router.

Même lecteur, même juge, même contexte que v82 (registre des occurrences locales inclus).
Seul changement : la consigne de la 2e passe compte les lignes du REGISTRE DES OCCURRENCES.
Écrit comptage_v90_res.jsonl.
"""
import json, sys, re, importlib.util
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("v82", HERE / "bench_v82_core_obs.py")
v82 = importlib.util.module_from_spec(spec); spec.loader.exec_module(v82)
D, ask, m = v82.D, v82.ask, v82.m

SYS_TABLE = v82.v59.SYS_TABLE
SYS_ANSWER = v82.v59.SYS_ANSWER
SYS_COMPTE = SYS_ANSWER + (
    " A numbered REGISTRE DES OCCURRENCES list is given in the context: each line is a "
    "mention by the user that carries a word of the question. Count only the lines that "
    "are a genuine instance of what the question asks (not a plan, a simile or someone "
    "else's event), then answer with that number."
)

import random
LOG = [json.loads(l) for l in open(HERE / "logs_core_v82.jsonl")]
OKS = [r["qi"] for r in LOG if r["j"] and re.search(r"how many|how much|total number|number of", r["question"], re.I)]
QIS = sorted(random.Random(2).sample(OKS, 60))
print("réussites de comptage au v82 :", len(OKS), "→ échantillon", len(QIS))


def run_one(qi):
    q = D[qi]
    ctx = v82.core_ctx(q, qi)
    tbl = ask(SYS_TABLE, f"CONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 500)
    ans = ask(SYS_COMPTE, f"EVIDENCE TABLE:\n{tbl}\n\nCONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 70)
    jp = m.JP.prompt_for(q["question_type"], q["question"], str(q.get("answer") or ""), ans)
    o = ask("", jp, 5)
    j = 1 if ("yes" in o.lower() and "no" not in o.lower()) else 0
    return {"qi": qi, "type": q["question_type"], "question": q["question"],
            "gold": str(q.get("answer") or "")[:200], "ans": str(ans)[:300], "j": j,
            "juge_brut": str(o)[:80]}


with ThreadPoolExecutor(max_workers=8) as ex:
    res = list(ex.map(run_one, QIS))

out = HERE / "comptage_v90_res.jsonl"
with open(out, "w") as f:
    for r in res:
        f.write(json.dumps(r, ensure_ascii=False) + "\n")
ok = sum(r["j"] for r in res)
print(f"v90 SYS_COMPTE sur réussites de comptage : {ok}/{len(res)} = {ok/len(res):.3f}")
print("coût :", round(v82.v59.v42.USAGE.get("cost", 0), 4), "$")

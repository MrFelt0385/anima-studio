#!/usr/bin/env python3
"""v80 — registre des occurrences + lecteur sur les 17 échecs de comptage (multi-session)."""
import json, sys
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import remedes_v72 as R

D, ask, m = R.D, R.ask, R.m
SYS_TABLE, SYS_ANSWER = R.SYS_TABLE, R.SYS_ANSWER

SYS_COMPTE = SYS_ANSWER + (
    " A numbered REGISTRE DES OCCURRENCES list is given in the context: each line is a "
    "mention by the user that carries a word of the question. Count only the lines that "
    "are a genuine instance of what the question asks (not a plan, a simile or someone "
    "else's event), then answer with that number."
)

Dg = {json.loads(l)["qi"]: json.loads(l) for l in open(HERE / "diag_echecs_v72.jsonl")}
B = {json.loads(l)["qi"]: json.loads(l) for l in open(HERE / "remedes_v72_base_res.jsonl")}
ECH = sorted(qi for qi in Dg if Dg[qi]["type"] == "multi-session" and B[qi]["j"] == 0
             and "how many" in Dg[qi]["question"].lower())
print("comptages restants :", len(ECH))


def run_one(qi):
    q = D[qi]
    ctx = R.ctx_of(q)
    tbl = ask(SYS_TABLE, f"CONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 500)
    ans = ask(SYS_COMPTE, f"EVIDENCE TABLE:\n{tbl}\n\nCONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 70)
    jp = m.JP.prompt_for("multi-session", q["question"], str(q.get("answer") or ""), ans)
    o = ask("", jp, 5)
    j = 1 if ("yes" in o.lower() and "no" not in o.lower()) else 0
    return {"qi": qi, "question": q["question"], "gold": str(q.get("answer") or "")[:120],
            "ans": str(ans)[:200], "j": j, "bg": str(o)[:60]}


out = HERE / "comptage_v80_res.jsonl"
with ThreadPoolExecutor(max_workers=6) as ex:
    for r in ex.map(run_one, ECH):
        with open(out, "a") as f:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")
        print(f"qi{r['qi']} j={r['j']} | {r['question'][:60]} | {r['ans'][:80]}")

g = sum(1 for l in open(out) if json.loads(l)["j"] == 1)
n = sum(1 for l in open(out))
print(f"COMPTAGE v80 : {g} / {n} récupérés")

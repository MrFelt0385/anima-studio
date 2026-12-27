#!/usr/bin/env python3
"""v73 — prompt de RECOMMANDATION dédié aux questions single-session-preference.

Cible : les 6 questions de préférence encore échouées au bras standard (v72 base),
puis --tous pour les 30 questions de préférence du banc.

Usage : python3 pref_v73.py [--tous]
"""
import json, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import remedes_v72 as R

D, ask, m = R.D, R.ask, R.m

SYS_REC = (
    "You answer a recommendation question about the user's history. Reply with ONE short "
    "sentence of plain prose - never a table, never a heading, never a list. Read the "
    "CONTEXT for what the user likes, does, owns or enjoyed (with dates). Recommend ONE "
    "concrete thing that builds on those tastes and NAME the specific items from the "
    "context (what they tried, bought or planned). If the question names something the "
    "context never mentions (a city, a product), still apply the tastes you found to that "
    "thing instead of saying there is no record. Tie the recommendation to the user's own "
    "situation described in the context (a problem, a habit, a purchase) and name it "
    "explicitly. Respect every constraint or dislike the user states (a time of day, a thing "
    "they avoid) and never suggest the thing they dislike. If the context shows nothing "
    "about the user's taste, say so briefly."
)

BASE = {json.loads(l)["qi"]: json.loads(l) for l in open(HERE / "remedes_v72_base_res.jsonl")}
if "--tous" in sys.argv:
    QIS = sorted(i for i, q in enumerate(D) if q["question_type"] == "single-session-preference")
    out = HERE / "pref_v73d_tous_res.jsonl"
else:
    QIS = sorted(qi for qi, r in BASE.items() if r["type"] == "single-session-preference" and not r["j"])
    out = HERE / "pref_v73d_res.jsonl"

print("questions :", len(QIS), "->", out.name)


def run_one(qi):
    q = D[qi]
    ctx = R.ctx_of(q)
    ans = ask(SYS_REC, f"CONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 120)
    jp = m.JP.prompt_for("single-session-preference", q["question"], str(q.get("answer") or ""), ans)
    o = ask("", jp, 5)
    j = 1 if ("yes" in o.lower() and "no" not in o.lower()) else 0
    return {"qi": qi, "type": "single-session-preference", "question": q["question"],
            "gold": str(q.get("answer") or "")[:200], "ans": str(ans)[:300], "j": j,
            "bg": str(o)[:60], "ctx_len": len(ctx)}


with ThreadPoolExecutor(max_workers=6) as ex:
    for r in ex.map(run_one, QIS):
        with open(out, "a") as f:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")
        print(f"qi{r['qi']} j={r['j']} | {r['question'][:80]}")
        print(f"   ans: {r['ans'][:180]}")

g = sum(1 for l in open(out) if json.loads(l)["j"] == 1)
t = sum(1 for l in open(out))
print(f"PRÉFÉRENCE v73 (prompt de recommandation) : {g} / {t} = {100 * g / t:.0f} %")

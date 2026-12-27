#!/usr/bin/env python3
"""v84 — T3 : le prompt SYS_REC (v73c) sur le contexte exact de v82 (occurrences locales incluses).

Mêmes 30 questions single-session-preference, même lecteur, même juge que v82.
Le seul changement vs v82 : une seule passe SYS_REC au lieu de la table + réponse.
Écrit pref_v84_res.jsonl.
"""
import json, sys, importlib.util
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("v82", HERE / "bench_v82_core_obs.py")
v82 = importlib.util.module_from_spec(spec); spec.loader.exec_module(v82)
D, ask, m = v82.D, v82.ask, v82.m

SYS_REC = (
    "You answer a recommendation question about the user's history. Reply with ONE short "
    "sentence of plain prose - never a table, never a heading, never a list. Read the "
    "CONTEXT for what the user likes, does, owns or enjoyed (with dates). Recommend ONE "
    "concrete thing that builds on those tastes and NAME the specific items from the "
    "context (what they tried, bought or planned). If the question names something the "
    "context never mentions (a city, a product), still apply the tastes you found to that "
    "thing instead of saying there is no record. Tie the recommendation to the user's own "
    "situation described in the context (a problem, a habit, a purchase) and name it "
    "explicitly. If the context shows nothing about the user's taste, say so briefly."
)

QIS = [i for i, q in enumerate(D) if q["question_type"] == "single-session-preference"]
print("questions :", len(QIS))


def run_one(qi):
    q = D[qi]
    ctx = v82.core_ctx(q, qi)
    ans = ask(SYS_REC, f"CONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 120)
    jp = m.JP.prompt_for("single-session-preference", q["question"], str(q.get("answer") or ""), ans)
    o = ask("", jp, 5)
    j = 1 if ("yes" in o.lower() and "no" not in o.lower()) else 0
    return {"qi": qi, "type": q["question_type"], "question": q["question"],
            "gold": str(q.get("answer") or "")[:200], "ans": str(ans)[:300], "j": j,
            "juge_brut": str(o)[:80]}


with ThreadPoolExecutor(max_workers=8) as ex:
    res = list(ex.map(run_one, QIS))

out = HERE / "pref_v84_res.jsonl"
with open(out, "w") as f:
    for r in res:
        f.write(json.dumps(r, ensure_ascii=False) + "\n")
ok = sum(r["j"] for r in res)
print(f"pref v84 (SYS_REC sur contexte v82) : {ok}/{len(res)} = {ok/len(res):.3f}")
print("coût :", round(v82.v59.v42.USAGE.get("cost", 0), 4), "$")

#!/usr/bin/env python3
"""v91 — T9 : le routeur de prompts en tête, sur les 500.

préférence (30/30, 0 FP) → SYS_REC (une passe)
comptage (how many/how much/total number/number of) → SYS_COMPTE (table + réponse + consigne)
sinon → le protocole v82 (table + SYS_ANSWER)
Même contexte (v82), même lecteur, même juge. Écrit logs_core_v91.jsonl.
"""
import json, re, importlib.util
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("v82", HERE / "bench_v82_core_obs.py")
v82 = importlib.util.module_from_spec(spec); spec.loader.exec_module(v82)
D, ask, m = v82.D, v82.ask, v82.m
v59 = v82.v59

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
SYS_COMPTE = v59.SYS_ANSWER + (
    " A numbered REGISTRE DES OCCURRENCES list is given in the context: each line is a "
    "mention by the user that carries a word of the question. Count only the lines that "
    "are a genuine instance of what the question asks (not a plan, a simile or someone "
    "else's event), then answer with that number."
)

POS = (r"\b(recommend\w*|suggest\w*|advice|tips|any ideas|ideas for|what should i|what do you think|"
       r"do you think|could there be|good idea|any thoughts|what would you)\b")
NEG = (r"\b(you (recommended|suggested|mentioned|told)|remind me|what was the name|the name of|"
       r"what did you|previous (chat|conversation)|last time)\b")
COM = r"how many|how much|total number|number of"


def route(t):
    if re.search(POS, t, re.I) and not re.search(NEG, t, re.I):
        return "pref"
    if re.search(COM, t, re.I):
        return "compte"
    return "std"


def run_one(qi):
    q = D[qi]; t = q["question"]
    ctx = v82.core_ctx(q, qi)
    r = route(t)
    if r == "pref":
        ans = ask(SYS_REC, f"CONTEXT:\n{ctx}\n\nQuestion: {t}", 120)
    else:
        tbl = ask(v59.SYS_TABLE, f"CONTEXT:\n{ctx}\n\nQuestion: {t}", 500)
        sysd = SYS_COMPTE if r == "compte" else v59.SYS_ANSWER
        ans = ask(sysd, f"EVIDENCE TABLE:\n{tbl}\n\nCONTEXT:\n{ctx}\n\nQuestion: {t}", 70)
    jp = m.JP.prompt_for(q["question_type"], t, str(q.get("answer") or ""), ans)
    o = ask("", jp, 5)
    j = 1 if ("yes" in o.lower() and "no" not in o.lower()) else 0
    return {"qi": qi, "type": q["question_type"], "question": t,
            "gold": str(q.get("answer") or "")[:200], "ans": str(ans)[:300], "j": j,
            "route": r, "ctx_len": len(ctx), "juge_brut": str(o)[:80]}


if __name__ == "__main__":
    from collections import Counter
    print("routes :", Counter(route(q["question"]) for q in D), flush=True)
    out = open(HERE / "logs_core_v91.jsonl", "w")
    res = []
    with ThreadPoolExecutor(max_workers=8) as ex:
        for i, r in enumerate(ex.map(run_one, range(len(D))), 1):
            res.append(r)
            out.write(json.dumps(r, ensure_ascii=False) + "\n"); out.flush()
            if i % 25 == 0:
                print(f"{i}/500 — {sum(x['j'] for x in res)}/{i} = {sum(x['j'] for x in res)/i:.3f}", flush=True)
    out.close()
    print(f"v91 ROUTÉ : {sum(x['j'] for x in res)}/500 = {sum(x['j'] for x in res)/500:.3f}")
    for rt in ("pref", "compte", "std"):
        s = [x for x in res if x["route"] == rt]
        print(f"  route {rt}: {sum(x['j'] for x in s)}/{len(s)} = {sum(x['j'] for x in s)/max(1,len(s)):.3f}")
    for t in sorted(set(x["type"] for x in res)):
        s = [x for x in res if x["type"] == t]
        print(f"  {t}: {sum(x['j'] for x in s)}/{len(s)} = {sum(x['j'] for x in s)/len(s):.3f}")
    print("coût :", round(v82.v59.v42.USAGE.get("cost", 0), 4), "$")

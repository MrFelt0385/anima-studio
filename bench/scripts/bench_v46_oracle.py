#!/usr/bin/env python3
"""v46 — E1-12b : routage par le type ORACLE (aide le routeur : l'étiquette du jeu).

Sert seulement de borne haute : si le routage parfait ne bat pas v44, l'idée est morte.

Usage : python3 bench_v46_oracle.py [TAG] [SEED]


Même deux-passes que v44 (table de preuves puis réponse), mais la consigne de la
2e passe change selon le type détecté dans la question (routeur regex déterministe) :
comptage, préférence, temps, mise à jour.

Usage : python3 bench_v45_route.py [TAG] [SEED]


Passe 1 : le lecteur n'respond PAS — il écrit un TABLEAU DE PREUVES (une ligne par
mention pertinente : date | orateur | citation verbatim | valeur | statut).
Passe 2 : il répond à partir du tableau + du contexte.

Contexte = celui de v42 (E1-10 : pièces datées + jours [jN] + prompt v2).
Échantillon = seed 42 (120 q), celui de la baseline 6 passages (0.811).

Usage : python3 bench_v44_table.py [TAG]
Écrit bench_v44_<TAG>.jsonl
"""
import importlib.util, json, sys
from pathlib import Path
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("v42", HERE / "bench_v42_e10.py")
v42 = importlib.util.module_from_spec(spec)
spec.loader.exec_module(v42)
m = v42.m
ask = v42.ask

SYS_TABLE = (
    "You prepare an ANSWER to a question about a user's history, but you do NOT answer yet. "
    "First build the EVIDENCE TABLE: one row per relevant mention found in the context, formatted as\n"
    "| date | speaker | verbatim quote (<= 20 words, copied exactly) | item or value | status (done/planned) |\n"
    "List EVERY mention that bears on the question — each occurrence is a row (counting questions need them all). "
    "Put the most recent rows LAST. Never invent a quote that is not in the context. "
    "After the table, add nothing but the row count as TOTAL: N."
)

SYS_BASE = (
    v42.SYS_T2
    + " An EVIDENCE TABLE prepared from the context is provided above the context. "
      "Use it: count every matching row, take the LATEST date when two values conflict, "
      "and copy the table's numbers. Answer in one short sentence."
)
SYS_BY = {
    "count": SYS_BASE + " This is a COUNTING question: count the rows of the table that match; write the rows you count, then the total.",
    "pref": SYS_BASE + " This is a PREFERENCE question: answer what the user likes, prefers or would prefer, from the rows; answer 'no record' only if no row mentions the user\'s taste.",
    "time": SYS_BASE + " This is a TIME question: use the [jN] day numbers; give the dates and the difference.",
    "update": SYS_BASE + " This is an UPDATE question: when two rows conflict, take the one with the LATEST date; ignore older values.",
    "default": SYS_BASE,
}
import re as _re


def router(qtext):
    t = qtext.lower()
    if _re.search(r"\bhow long\b|\bhow many (days|weeks|months|years|hours|minutes)\b|\bwhen\b|\bhow old\b", t):
        return "time"
    if _re.search(r"\bhow many\b|\bhow much\b|\bhow often\b|\bnumber of\b", t):
        return "count"
    if _re.search(r"\bprefer\b|\bwould\b|\blike\b|\bsuggest|\brecommend|\bfavorite\b", t):
        return "pref"
    if _re.search(r"\bcurrently\b|\bcurrent\b|\bnow\b|\blatest\b|\bstill\b", t):
        return "update"
    return "default"


def run(args):
    q, obs_raw = args
    qi = m.QINDEX[id(q)]
    ctx, _, _ = v42.build_ctx(q, obs_raw)
    tbl = ask(SYS_TABLE, f"CONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 500)
    kind = {"temporal-reasoning": "time", "single-session-preference": "pref", "knowledge-update": "update", "multi-session": "count"}.get(q["question_type"], "default")
    ans = ask(SYS_BY[kind], f"EVIDENCE TABLE:\n{tbl}\n\nCONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 70)
    jprompt = m.JP.prompt_for(q["question_type"], q["question"], str(q.get("answer") or ""), ans)
    o = ask("", jprompt, 5)
    j = 1 if ("yes" in o.lower() and "no" not in o.lower()) else 0
    return {"qi": qi, "type": q["question_type"], "route": kind, "j": j, "juge_brut": str(o)[:100],
            "ans": str(ans)[:200], "gold": str(q.get("answer") or "")[:200],
            "table_len": len(tbl), "ctx_len": len(ctx)}


def main():
    tag = sys.argv[1] if len(sys.argv) > 1 else "A"
    seed = int(sys.argv[2]) if len(sys.argv) > 2 else 42
    per_type = 20
    by = defaultdict(list)
    for qi, q in enumerate(m.D):
        by[q["question_type"]].append(qi)
    import random
    rng = random.Random(seed)
    sample = []
    for t in sorted(by):
        sample += rng.sample(by[t], min(per_type, len(by[t])))
    sample.sort()
    obsdir = HERE / ("diag_v38" if seed == 42 else "diag_v43") / "obs"
    obs = {qi: (obsdir / f"q{qi}.txt").read_text() for qi in sample}
    out = []
    with ThreadPoolExecutor(max_workers=8) as ex:
        for i, r in enumerate(ex.map(run, [(m.D[qi], obs[qi]) for qi in sample]), 1):
            out.append(r)
            if i % 30 == 0:
                print(f"pass 1 … {i}/{len(sample)}", flush=True)
    with open(HERE / f"bench_v46_{tag}.jsonl", "w") as f:
        for r in out:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")
    j = sum(r["j"] for r in out)
    print(f"pass 1 : {j}/{len(out)} = {j / len(out):.3f} | coût {v42.USAGE['cost']:.3f} $", flush=True)


if __name__ == "__main__":
    main()

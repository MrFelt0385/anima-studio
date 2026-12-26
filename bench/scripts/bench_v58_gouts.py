#!/usr/bin/env python3
"""v58 — E1-23 « bloc GOÛTS » (piste 4 de la 2e passe, GLM/DeepSeek/Qwen) :
regex déterministe sur les tours user (like/love/prefer/…), bloc injecté pour les questions de suggestion,
+ interdiction de répondre « no record » quand le bloc est non vide.

Usage : python3 bench_v58_gouts.py [TAG] [SEED]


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

SYS_ANSWER = (
    v42.SYS_T2
    + " An EVIDENCE TABLE prepared from the context is provided above the context. "
      "Use it: count every matching row, take the LATEST date when two values conflict, "
      "and copy the table's numbers. Answer in one short sentence."
)


import re as _re3
_RX_SUGG = _re3.compile(r"\b(suggest|recommend|recommendation|advice|advise|any (ideas?|tips?|suggestions?)|what should i|help me (find|choose|pick)|would .*?(like|prefer|enjoy|love)|what would i like)\b", _re3.I)
_RX_GOUT = _re3.compile(r"\b(i (?:really |also |just |do |would )?(?:like|love|prefer|enjoy|adore|hate|dislike|can't stand|don't like|am a fan of|'m a fan of|'m into|am into|am fond of)|my favou?rite|i'?d (?:like|love|prefer|rather)|i usually|i always|i never)\b", _re3.I)

def gouts_block(q):
    lines, *_ = m.prep_lme(q)
    gl = [l for l in lines if "— user:" in l and _RX_GOUT.search(l)]
    if not gl:
        return "", 0
    gl = gl[:30]
    return "## GOÛTS — ce que l'utilisateur aime ou préfère (extrait de tout l'historique, ordre chronologique)\n" + "\n".join("- " + l[:260] for l in gl), len(gl)

def run(args):
    q, obs_raw = args
    qi = m.QINDEX[id(q)]
    ctx, _, _ = v42.build_ctx(q, obs_raw)
    sysans = SYS_ANSWER
    nog = 0
    sugg = bool(_RX_SUGG.search(q["question"]))
    if sugg:
        gb, nog = gouts_block(q)
        if gb:
            ctx = ctx + "\n\n" + gb
            sysans = SYS_ANSWER + " A GOÛTS block lists what the user likes (extracted from the whole history). For this suggestion question, ground your suggestion in it; never answer that you have no record when the GOÛTS block is not empty."
    tbl = ask(SYS_TABLE, f"CONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 500)
    ans = ask(sysans, f"EVIDENCE TABLE:\n{tbl}\n\nCONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 70)
    jprompt = m.JP.prompt_for(q["question_type"], q["question"], str(q.get("answer") or ""), ans)
    o = ask("", jprompt, 5)
    j = 1 if ("yes" in o.lower() and "no" not in o.lower()) else 0
    return {"qi": qi, "type": q["question_type"], "j": j, "juge_brut": str(o)[:100],
            "ans": str(ans)[:200], "gold": str(q.get("answer") or "")[:200],
            "table_len": len(tbl), "ctx_len": len(ctx), "sugg": int(sugg), "gouts": nog}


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
    with open(HERE / f"bench_v58_{tag}.jsonl", "w") as f:
        for r in out:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")
    j = sum(r["j"] for r in out)
    print(f"pass 1 : {j}/{len(out)} = {j / len(out):.3f} | coût {v42.USAGE['cost']:.3f} $", flush=True)


if __name__ == "__main__":
    main()

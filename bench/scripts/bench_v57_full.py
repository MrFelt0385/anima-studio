#!/usr/bin/env python3
"""v57 — BANC COMPLET LongMemEval-S (500 questions) avec le deux-passes E1-11.

Usage : python3 bench_v57_full.py [TAG]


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


def run(args):
    q, obs_raw = args
    qi = m.QINDEX[id(q)]
    ctx, _, _ = v42.build_ctx(q, obs_raw)
    tbl = ask(SYS_TABLE, f"CONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 500)
    ans = ask(SYS_ANSWER, f"EVIDENCE TABLE:\n{tbl}\n\nCONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 70)
    jprompt = m.JP.prompt_for(q["question_type"], q["question"], str(q.get("answer") or ""), ans)
    o = ask("", jprompt, 5)
    j = 1 if ("yes" in o.lower() and "no" not in o.lower()) else 0
    return {"qi": qi, "type": q["question_type"], "j": j, "juge_brut": str(o)[:100],
            "ans": str(ans)[:200], "gold": str(q.get("answer") or "")[:200],
            "table_len": len(tbl), "ctx_len": len(ctx)}



OBSFULL = HERE / "diag_full" / "obs"


def ensure_obs(qis):
    OBSFULL.mkdir(parents=True, exist_ok=True)
    import shutil
    for qi in qis:
        dst = OBSFULL / f"q{qi}.txt"
        if dst.exists():
            continue
        for d in ("diag_v38", "diag_v43", "diag_v37"):
            s = HERE / d / "obs" / f"q{qi}.txt"
            if s.exists():
                shutil.copy(s, dst); break
    todo = [qi for qi in qis if not (OBSFULL / f"q{qi}.txt").exists()]
    print(f"obs : {len(qis)-len(todo)} déjà là, {len(todo)} à calculer", flush=True)
    if not todo:
        return
    def one(qi):
        q = m.D[qi]
        try:
            o = m.compress(m.flat(q))
        except Exception as e:
            return qi, 0, str(e)[:100]
        (OBSFULL / f"q{qi}.txt").write_text(o or "")
        return qi, len(o or ""), ""
    with ThreadPoolExecutor(max_workers=4) as ex:
        for i, (qi, n, err) in enumerate(ex.map(one, todo), 1):
            if i % 20 == 0 or err:
                print(f"obs {i}/{len(todo)} qi={qi} len={n} {err}", flush=True)


def main():
    tag = sys.argv[1] if len(sys.argv) > 1 else "full"
    qis = list(range(len(m.D)))
    ensure_obs(qis)
    obsdir = OBSFULL
    obs = {qi: (obsdir / f"q{qi}.txt").read_text() for qi in qis}
    out = []
    with ThreadPoolExecutor(max_workers=8) as ex:
        for i, r in enumerate(ex.map(run, [(m.D[qi], obs[qi]) for qi in qis]), 1):
            out.append(r)
            if i % 25 == 0:
                print(f"pass 1 … {i}/{len(qis)} acc {sum(x['j'] for x in out)/len(out):.3f}", flush=True)
    with open(HERE / f"bench_v57_{tag}.jsonl", "w") as f:
        for r in out:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")
    j = sum(r["j"] for r in out)
    print(f"FULL : {j}/{len(out)} = {j/len(out):.3f} | coût {v42.USAGE['cost']:.3f} $", flush=True)


if __name__ == "__main__":
    main()

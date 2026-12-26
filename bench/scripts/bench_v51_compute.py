#!/usr/bin/env python3
"""v51 — E1-17 : table de calcul pré-calculée (Kimi 3) — le cœur compte les lignes et les dates
de la table de preuves et impose ces chiffres au lecteur.

Usage : python3 bench_v51_compute.py [TAG] [SEED]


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


import re as _re, datetime as _dt

def compute_block(tbl):
    rows = [l for l in tbl.split("\n") if l.strip().startswith("|") and "---" not in l]
    ds = sorted(set(_re.findall(r"\b\d{4}-\d{2}-\d{2}\b", tbl)))
    out = [f"lignes du tableau: {len(rows)}"]
    if ds:
        out.append(f"dates citees: {ds[0]} -> {ds[-1]}")
        if len(ds) > 1:
            try:
                a = _dt.date.fromisoformat(ds[0]); b = _dt.date.fromisoformat(ds[-1])
                out.append(f"ecart premiere->derniere date: {(b - a).days} jours")
            except Exception:
                pass
    return " | ".join(out)


def run(args):
    q, obs_raw = args
    qi = m.QINDEX[id(q)]
    ctx, _, _ = v42.build_ctx(q, obs_raw)
    tbl = ask(SYS_TABLE, f"CONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 500)
    calc = compute_block(tbl)
    ans = ask(SYS_ANSWER, f"EVIDENCE TABLE:\n{tbl}\n\nCALCULS DETERMINISTES (comptes du cœur, à recopier tels quels): {calc}\n\nCONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 70)
    jprompt = m.JP.prompt_for(q["question_type"], q["question"], str(q.get("answer") or ""), ans)
    o = ask("", jprompt, 5)
    j = 1 if ("yes" in o.lower() and "no" not in o.lower()) else 0
    return {"qi": qi, "type": q["question_type"], "j": j, "juge_brut": str(o)[:100],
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
    with open(HERE / f"bench_v51_{tag}.jsonl", "w") as f:
        for r in out:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")
    j = sum(r["j"] for r in out)
    print(f"pass 1 : {j}/{len(out)} = {j / len(out):.3f} | coût {v42.USAGE['cost']:.3f} $", flush=True)


if __name__ == "__main__":
    main()

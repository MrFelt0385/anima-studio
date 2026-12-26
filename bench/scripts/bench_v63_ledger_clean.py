#!/usr/bin/env python3
"""v63 — E1-28 : dossier de ledger NETTOYÉ (dédoublonné, valeurs en inclusion fusionnées) à la place de THEME.

Usage : python3 bench_v61_ledger.py [TAG] [SEED]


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


import re as _re6

_LEDGER = HERE / "diag_etoiles" / "ledger"
_STOP6 = set("what which how many much there have with this that from your about when where would could does did were been they them their than then also into over some more most other only just like make made know need want used using times total number kind the and for you are was not but all can her his she our out day days week weeks month months year years about after before since last".split())


def _ledger_rows(qi):
    p = _LEDGER / f"q{qi}.txt"
    if not p.exists():
        return []
    rows = []
    for l in p.read_text().split("\n"):
        if l.count("|") < 6:
            continue
        c = [x.strip() for x in l.split("|")]
        ent, attr, val, ed, kind = c[0], c[1], c[2], c[3], c[4]
        q = "|".join(c[5:-1]).strip().strip('"')
        sd = c[-1]
        rows.append({"entity": ent, "attr": attr, "val": val, "ed": ed, "kind": kind, "quote": q, "sd": sd})
    return rows


def _nrm(v):
    return _re6.sub(r"[^a-z0-9 ]", " ", str(v).lower()).strip()


def _clean(rows):
    seen, out = set(), []
    for r in rows:
        k = (_nrm(r["entity"]), _nrm(r["attr"]), _nrm(r["val"]), _nrm(r["sd"]))
        if k in seen:
            continue
        seen.add(k); out.append(r)
    from collections import defaultdict as _dd
    g = _dd(list)
    for r in out:
        g[(_nrm(r["entity"]), _nrm(r["attr"]))].append(r)
    keep = []
    for k, rs in g.items():
        vals = [_nrm(r["val"]) for r in rs]
        for i, r in enumerate(rs):
            v = vals[i]
            if len(v) >= 4 and any(v != w and v in w for j, w in enumerate(vals) if j != i):
                continue
            keep.append(r)
    return keep


def dossier(q, qi, cap=30):
    rows = _clean(_ledger_rows(qi))
    if not rows:
        return ""
    toks = [w for w in _re6.findall(r"[a-z0-9]{3,}", q["question"].lower()) if w not in _STOP6]
    if not toks:
        toks = []
    scored = []
    for r in rows:
        hay = (r["entity"] + " " + r["attr"] + " " + r["val"] + " " + r["quote"]).lower()
        sc = sum(1 for t in toks if t in hay)
        scored.append((sc, r))
    scored.sort(key=lambda x: (-x[0], str(x[1]["sd"])))
    keep = [r for sc, r in scored[:cap] if sc > 0 or True]
    keep.sort(key=lambda r: (str(r["sd"]), str(r["ed"])))
    out = []
    for r in keep:
        out.append(f"- {r['sd']} | {r['entity']} · {r['attr']} = {r['val']} | {r['kind']} | « {r['quote'][:200]} »" + (f" | événement {r['ed']}" if r['ed'] not in ("-", "", "—") else ""))
    return "## THEME — LEDGER DES FAITS (dossier de la question)\n" + "\n".join(out)


def run(args):
    q, obs_raw = args
    qi = m.QINDEX[id(q)]
    ctx, _, _ = v42.build_ctx(q, obs_raw)
    dos = dossier(q, qi)
    if dos:
        ctx = _re6.sub(r"## THEME — OBSERVATIONS.*?(?=\n\n## LE LEVIER)", lambda _m: dos, ctx, count=1, flags=_re6.S)
    tbl = ask(SYS_TABLE, f"CONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 500)
    ans = ask(SYS_ANSWER, f"EVIDENCE TABLE:\n{tbl}\n\nCONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 70)
    jprompt = m.JP.prompt_for(q["question_type"], q["question"], str(q.get("answer") or ""), ans)
    o = ask("", jprompt, 5)
    j = 1 if ("yes" in o.lower() and "no" not in o.lower()) else 0
    return {"qi": qi, "type": q["question_type"], "j": j, "juge_brut": str(o)[:100],
            "ans": str(ans)[:200], "gold": str(q.get("answer") or "")[:200],
            "table_len": len(tbl), "ctx_len": len(ctx), "dossier_len": len(dos)}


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
    with open(HERE / f"bench_v63_{tag}.jsonl", "w") as f:
        for r in out:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")
    j = sum(r["j"] for r in out)
    print(f"pass 1 : {j}/{len(out)} = {j / len(out):.3f} | coût {v42.USAGE['cost']:.3f} $", flush=True)


if __name__ == "__main__":
    main()

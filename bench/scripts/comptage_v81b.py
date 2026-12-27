#!/usr/bin/env python3
"""v81 — TallyMem : le lecteur écrit une spécification, le code compte sur le registre."""
import json, re, sys
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import remedes_v72 as R

D, ask, m = R.D, R.ask, R.m

SYS_SPEC = (
    "You are given a numbered REGISTRE DES OCCURRENCES: one line per mention in the user's "
    "history that carried a word of the question (date | quote). Decide which lines are "
    "genuine instances of what the question asks. Write ONLY a JSON object:\n"
    '{"include": ["substring", ...], "exclude": ["substring", ...]}\n'
    "Each include substring must be literal lowercase text that APPEARS IN the registry "
    "lines (copy it from a line you consider genuine); short (1-3 words) so every genuine "
    "line matches. A line counts when it contains an include and no exclude.\n"
    "Exclude substrings mark lines that mention the topic but are NOT instances: a plan, a "
    "wish, a class exercise, a job role, someone else's event, an unrelated object.\n"
    "JSON only, no prose."
)

SYS_REP = (
    "Answer the question in ONE short sentence. The count is given: it was computed "
    "deterministically by matching the specification over the occurrence registry. Use that "
    "number; you may name the items from the selected lines."
)

Dg = {json.loads(l)["qi"]: json.loads(l) for l in open(HERE / "diag_echecs_v72.jsonl")}
B = {json.loads(l)["qi"]: json.loads(l) for l in open(HERE / "remedes_v72_base_res.jsonl")}
ECH = sorted(qi for qi in Dg if Dg[qi]["type"] == "multi-session" and B[qi]["j"] == 0
             and "how many" in Dg[qi]["question"].lower())
print("comptages restants :", len(ECH))


def extraire_registre(ctx):
    i = ctx.find("### REGISTRE DES OCCURRENCES")
    if i < 0:
        return []
    j = ctx.find("\n### ", i + 5)
    bloc = ctx[i:j if j > 0 else len(ctx)]
    lignes = []
    for l in bloc.split("\n"):
        mm = re.match(r"^(\d+)\.\s*(.*)$", l)
        if mm:
            lignes.append((int(mm.group(1)), mm.group(2)))
    return lignes


def executer(lignes, spec):
    inc = [str(w).lower().strip() for w in (spec.get("include") or []) if str(w).strip()]
    exc = [str(w).lower().strip() for w in (spec.get("exclude") or []) if str(w).strip()]
    if not inc:
        return []
    sel = []
    for n, t in lignes:
        low = t.lower()
        if any(w in low for w in inc) and not any(w in low for w in exc):
            sel.append((n, t))
    return sel


def run_one(qi):
    q = D[qi]
    ctx = R.ctx_of(q)
    lignes = extraire_registre(ctx)
    if not lignes:
        return {"qi": qi, "question": q["question"], "j": 0, "ans": "pas de registre",
                "spec": None, "n": 0}
    bloc = "\n".join(f"{n}. {t}" for n, t in lignes)
    sp = ask(SYS_SPEC, f"REGISTRE:\n{bloc}\n\nQuestion: {q['question']}", 200)
    def lire_spec(txt):
        mm = re.search(r"\{.*\}", txt, re.S)
        if not mm:
            return {}
        try:
            return json.loads(mm.group(0))
        except Exception:
            return {}
    spec = lire_spec(sp)
    sel = executer(lignes, spec)
    if not sel:
        sp = ask(SYS_SPEC, f"REGISTRE:\n{bloc}\n\nQuestion: {q['question']}\n\n"
                           "No line matched your last JSON. The include substrings must be "
                           "literal text present in the lines. Rewrite the JSON.", 200)
        spec = lire_spec(sp)
        sel = executer(lignes, spec)
    det = "\n".join(f"- {t[:150]}" for _, t in sel[:40])
    ans = ask(SYS_REP, f"Question: {q['question']}\n\nSelected lines ({len(sel)}):\n{det}\n\n"
                       f"The deterministic count is {len(sel)}.\nAnswer:", 70)
    jp = m.JP.prompt_for("multi-session", q["question"], str(q.get("answer") or ""), ans)
    o = ask("", jp, 5)
    j = 1 if ("yes" in o.lower() and "no" not in o.lower()) else 0
    return {"qi": qi, "question": q["question"], "gold": str(q.get("answer") or "")[:120],
            "ans": str(ans)[:200], "j": j, "spec": spec, "n": len(sel), "nreg": len(lignes)}


out = HERE / "comptage_v81b_res.jsonl"
with ThreadPoolExecutor(max_workers=6) as ex:
    for r in ex.map(run_one, ECH):
        with open(out, "a") as f:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")
        print(f"qi{r['qi']} j={r['j']} n={r['n']} | {r['question'][:55]} | {r['ans'][:70]}")

g = sum(1 for l in open(out) if json.loads(l)["j"] == 1)
n = sum(1 for l in open(out))
print(f"COMPTAGE v81 : {g} / {n} récupérés")

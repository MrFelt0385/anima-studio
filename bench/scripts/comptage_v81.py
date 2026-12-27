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
    "history that carried a word of the question (date | quote). Write ONLY a JSON object "
    "saying which numbered lines count for the question:\n"
    '{"include": ["word", ...], "exclude": ["word", ...]}\n'
    "include: 1 to 4 literal lowercase words (or 2-word phrases) that every genuine instance contains.\n"
    "exclude: literal lowercase words (or phrases) that mark a line which mentions the topic "
    "but is NOT an instance (a plan, a wish, someone else's event, an unrelated object).\n"
    "No prose. JSON only."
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
    mm = re.search(r"\{.*\}", sp, re.S)
    spec = {}
    if mm:
        try:
            spec = json.loads(mm.group(0))
        except Exception:
            spec = {}
    sel = executer(lignes, spec)
    det = "\n".join(f"- {t[:150]}" for _, t in sel[:40])
    ans = ask(SYS_REP, f"Question: {q['question']}\n\nSelected lines ({len(sel)}):\n{det}\n\n"
                       f"The deterministic count is {len(sel)}.\nAnswer:", 70)
    jp = m.JP.prompt_for("multi-session", q["question"], str(q.get("answer") or ""), ans)
    o = ask("", jp, 5)
    j = 1 if ("yes" in o.lower() and "no" not in o.lower()) else 0
    return {"qi": qi, "question": q["question"], "gold": str(q.get("answer") or "")[:120],
            "ans": str(ans)[:200], "j": j, "spec": spec, "n": len(sel), "nreg": len(lignes)}


out = HERE / "comptage_v81_res.jsonl"
with ThreadPoolExecutor(max_workers=6) as ex:
    for r in ex.map(run_one, ECH):
        with open(out, "a") as f:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")
        print(f"qi{r['qi']} j={r['j']} n={r['n']} | {r['question'][:55]} | {r['ans'][:70]}")

g = sum(1 for l in open(out) if json.loads(l)["j"] == 1)
n = sum(1 for l in open(out))
print(f"COMPTAGE v81 : {g} / {n} récupérés")

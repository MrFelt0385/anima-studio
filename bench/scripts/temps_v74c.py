#!/usr/bin/env python3
"""v74 — prompt temporel dédié + bloc TEMPORAL calculé par le code, sur les 13 échecs
temporels restants (contexte actuel, paire au bras standard de v72)."""
import datetime, json, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import remedes_v72 as R

D = R.D
ask = R.ask
m = R.m
SYS_TABLE = R.SYS_TABLE
ANIMA = R.ANIMA

SYS_TIME = (
    "You answer a question about time. A TEMPORAL block, computed by code, gives the question "
    "date and, when the question contains a relative time, the target window. "
    "When a window is given: the answer is the event whose ISO date (YYYY-MM-DD) falls INSIDE "
    "the window; discard events whose date is outside the window, even if they look similar. "
    "Dates are written YYYY-MM-DD: compare them as numbers (smallest = earliest), never by "
    "day/month order. For 'how many days/weeks' questions, compute from the ISO dates and show "
    "the subtraction (days / 7 for weeks). Reply with ONE short sentence of plain prose - "
    "never a table, never a heading, never a list."
)


def bloc_temp(q):
    qd = q["question_date"][:10].replace("/", "-")
    o = subprocess.run([ANIMA, "temps", q["question"], "--le", qd],
                       capture_output=True, text=True).stdout.strip()
    lines = [f"question date: {qd}"]
    w = re.search(r"du (\d{4}-\d{2}-\d{2}) au (\d{4}-\d{2}-\d{2})", o)
    p = re.search(r"→ (\d{4}-\d{2}-\d{2})", o)
    if w:
        lines.append(f"target window: {w.group(1)} to {w.group(2)} (inclusive)")
    elif p:
        d = datetime.date.fromisoformat(p.group(1))
        lines.append(f"target date: {d.isoformat()} (window {d - datetime.timedelta(3)} to {d + datetime.timedelta(3)})")
    else:
        lines.append("no relative time expression: compare the ISO dates of the candidates directly.")
    return "\n".join(lines)


G = {json.loads(l)["qi"]: json.loads(l) for l in open(HERE / "diag_echecs_v72.jsonl")}
ECH = sorted(qi for qi in G if G[qi]["type"] == "temporal-reasoning")
print("temporels restants :", len(ECH))


def run_one(qi):
    q = D[qi]
    ctx = R.ctx_of(q)
    tbl = ask(SYS_TABLE, f"CONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 500)
    bt = bloc_temp(q)
    ans = ask(SYS_TIME, f"TEMPORAL:\n{bt}\n\nEVIDENCE TABLE:\n{tbl}\n\nCONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 90)
    jp = m.JP.prompt_for("temporal-reasoning", q["question"], str(q.get("answer") or ""), ans)
    o = ask("", jp, 5)
    j = 1 if ("yes" in o.lower() and "no" not in o.lower()) else 0
    return {"qi": qi, "question": q["question"], "gold": str(q.get("answer") or "")[:200],
            "bloc": bt, "ans": str(ans)[:300], "j": j, "bg": str(o)[:60]}


out = HERE / "temps_v74c_res.jsonl"
with ThreadPoolExecutor(max_workers=6) as ex:
    for r in ex.map(run_one, ECH):
        with open(out, "a") as f:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")
        print(f"qi{r['qi']} j={r['j']} | bloc: {r['bloc'].splitlines()[1][:60]} | {r['question'][:60]}")

g = sum(1 for l in open(out) if json.loads(l)["j"] == 1)
n = sum(1 for l in open(out))
print(f"TEMPOREL v74 : {g} / {n} récupérés")

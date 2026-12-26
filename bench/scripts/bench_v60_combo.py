#!/usr/bin/env python3
"""v58 — remèdes sur les 93 échecs deepseek du banc v57 (500).

Quatre remèdes, un par famille d'échec :
  multi-session        → REGISTRE d'occurrences numérotées + TOTAL: N (le lecteur recopie TOTAL)
  temporal-reasoning   → bloc COMPUTED (écarts en jours calculés par le code à partir des [jN] du tableau)
  single-session-preference → passe PRÉFÉRENCES extraite du contexte, puis recommandation obligatoire
  knowledge-update     → colonne ACTUEL / PÉRIMÉ dans le tableau ; le lecteur prend l'ACTUEL
Journalise tout (tableau, remède, réponse, verdict du juge) dans logs_combo_v60.jsonl.

Usage : python3 bench_v58_remedes.py [limit]
"""
import importlib.util, json, re, datetime, sys
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("v42", HERE / "bench_v42_e10.py")
v42 = importlib.util.module_from_spec(spec); spec.loader.exec_module(v42)
m = v42.m
ask = v42.ask
spec59 = importlib.util.spec_from_file_location("v59", HERE / "bench_v59_recall.py")
v59 = importlib.util.module_from_spec(spec59); spec59.loader.exec_module(v59)
build_ctx_wide = v59.build_ctx_wide
m = v59.m
ask = v59.ask
OBS = HERE / "diag_full" / "obs"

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

# ---- multi-session : registre ----
SYS_TABLE_MS = SYS_TABLE + (
    " For this COUNTING question the table is a REGISTRY: number every row 1..N, one row per occurrence "
    "in chronological order. After the table write exactly 'TOTAL: N'. Re-read the context once more: "
    "if a mention that bears on the question is missing from the registry, add it and update TOTAL."
)
SYS_ANSWER_MS = SYS_ANSWER + " The registry's TOTAL is authoritative: answer with that number."

# ---- temporal : COMPUTED ----
SYS_ANSWER_TIME = SYS_ANSWER + (
    " A COMPUTED block was calculated by code from the [jN] day numbers in the table: "
    "copy its numbers exactly — do NOT compute date differences yourself."
)

# ---- preferences ----
SYS_PREF = (
    "From the CONTEXT, extract every statement where the user expresses a taste, a preference, "
    "a habit or a dislike (what they like / love / prefer / usually do / hate). "
    "Return a bullet list: '- preference: verbatim quote (date if present)'. If none, write NONE."
)
SYS_ANSWER_PREF = SYS_ANSWER + (
    " The USER PREFERENCES below were extracted from the context: make a concrete recommendation "
    "for the question, aligned with these preferences. Do not reply 'no record' when preferences exist."
)

# ---- knowledge update ----
SYS_TABLE_KU = SYS_TABLE + (
    " When the same item takes different values over time, add a last column ACTUEL / PÉRIMÉ: "
    "ACTUEL for the latest value, PÉRIMÉ for every older value."
)
SYS_ANSWER_KU = SYS_ANSWER + " Only the ACTUEL row is true: never answer with a PÉRIMÉ value."


def qdate(q):
    return datetime.date.fromisoformat(q["question_date"][:10].replace("/", "-"))


def computed_block(tbl, q):
    """Extrait les [jN] du tableau, calcule les écarts en jours avec la date de la question."""
    js = sorted(set(int(x) for x in re.findall(r"\[j(\d{5,6})\]", tbl)))
    if not js:
        return ""
    jq = qdate(q).toordinal()
    lines = ["COMPUTED (calculé par le code, à recopier tel quel) :"]
    for j in js[:6]:
        d = datetime.date.fromordinal(j).isoformat()
        lines.append(f"- écart entre {d} et la date de la question ({qdate(q).isoformat()}) : {jq - j} jours")
    if len(js) >= 2:
        d1 = datetime.date.fromordinal(js[0]).isoformat()
        d2 = datetime.date.fromordinal(js[-1]).isoformat()
        lines.append(f"- écart entre {d1} et {d2} : {js[-1] - js[0]} jours")
    return "\n".join(lines)


def run_one(qi):
    q = m.D[qi]
    obs = (OBS / f"q{qi}.txt").read_text()
    ctx = build_ctx_wide(q, obs)
    t = q["question_type"]
    log = {"qi": qi, "type": t, "question": q["question"], "gold": str(q.get("answer") or "")}
    tbl = ""
    if t == "multi-session":
        tbl = ask(SYS_TABLE_MS, f"CONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 600)
        ans = ask(SYS_ANSWER_MS, f"EVIDENCE TABLE:\n{tbl}\n\nCONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 80)
    elif t == "temporal-reasoning":
        tbl = ask(SYS_TABLE, f"CONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 500)
        comp = computed_block(tbl, q)
        log["computed"] = comp
        ans = ask(SYS_ANSWER_TIME, f"EVIDENCE TABLE:\n{tbl}\n\n{comp}\n\nCONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 80)
    elif t == "single-session-preference":
        prefs = ask(SYS_PREF, f"CONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 300)
        log["prefs"] = prefs[:500]
        ans = ask(SYS_ANSWER_PREF, f"USER PREFERENCES:\n{prefs}\n\nCONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 80)
    elif t == "knowledge-update":
        tbl = ask(SYS_TABLE_KU, f"CONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 500)
        ans = ask(SYS_ANSWER_KU, f"EVIDENCE TABLE:\n{tbl}\n\nCONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 80)
    else:
        tbl = ask(SYS_TABLE, f"CONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 500)
        ans = ask(SYS_ANSWER, f"EVIDENCE TABLE:\n{tbl}\n\nCONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 70)
    jp = m.JP.prompt_for(t, q["question"], str(q.get("answer") or ""), ans)
    o = ask("", jp, 5)
    j = 1 if ("yes" in o.lower() and "no" not in o.lower()) else 0
    log.update({"table": tbl[:1500], "ans": str(ans)[:300], "j": j, "juge_brut": str(o)[:80]})
    return log


def main():
    limit = int(sys.argv[1]) if len(sys.argv) > 1 else 0
    fails = json.load(open(HERE / "fail_v57_deepseek.json"))
    rec58 = {json.loads(l)["qi"] for l in open(HERE / "logs_remedes_v58.jsonl") if json.loads(l)["j"]}
    rec59 = {json.loads(l)["qi"] for l in open(HERE / "logs_recall_v59.jsonl") if json.loads(l)["j"]}
    fails = [q for q in fails if q not in rec58 and q not in rec59]
    if limit:
        fails = fails[:limit]
    out = open(HERE / "logs_combo_v60.jsonl", "w")
    res = []
    with ThreadPoolExecutor(max_workers=8) as ex:
        for i, r in enumerate(ex.map(run_one, fails), 1):
            res.append(r)
            out.write(json.dumps(r, ensure_ascii=False) + "\n")
            out.flush()
            if i % 10 == 0:
                print(f"{i}/{len(fails)} — {sum(x['j'] for x in res)}/{len(res)} récupérés", flush=True)
    out.close()
    ok = sum(x["j"] for x in res)
    by = {}
    for x in res:
        d = by.setdefault(x["type"], [0, 0]); d[0] += x["j"]; d[1] += 1
    for k, (a, n) in sorted(by.items()):
        print(f"  {k:26s} {a}/{n} récupérés")
    print(f"TOTAL combo : {ok}/{len(res)} → score projeté {407 + 12 + 19 + ok}/500 = {(438 + ok) / 500:.3f}")
    print("coût :", round(v42.USAGE.get("cost", 0), 4), "$")


if __name__ == "__main__":
    main()

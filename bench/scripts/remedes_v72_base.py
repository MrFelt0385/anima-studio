#!/usr/bin/env python3
"""v72 — remèdes v58 (registre, COMPUTED, PRÉFÉRENCES, ACTUEL/PÉRIMÉ) sur les 80 échecs v68.

Le contexte est celui du moteur d'aujourd'hui (anima contexte --large --today).
Usage : python3 remedes_v72.py [limit]
"""
import datetime, importlib.util, json, os, re, shutil, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import cible_temps_llm as C  # D, ask, v59 (SYS_TABLE, SYS_ANSWER)

D = C.D
ask = C.ask
v59 = C.v59
m = C.m
ANIMA = C.ANIMA

SYS_TABLE = v59.SYS_TABLE
SYS_ANSWER = v59.SYS_ANSWER

SYS_TABLE_MS = SYS_TABLE + (
    " For this COUNTING question the table is a REGISTRY: number every row 1..N, one row per occurrence "
    "in chronological order. After the table write exactly 'TOTAL: N'. Re-read the context once more: "
    "if a mention that bears on the question is missing from the registry, add it and update TOTAL."
)
SYS_ANSWER_MS = SYS_ANSWER + " The registry's TOTAL is authoritative: answer with that number."

SYS_ANSWER_TIME = SYS_ANSWER + (
    " A COMPUTED block was calculated by code from the [jN] day numbers in the table: "
    "copy its numbers exactly — do NOT compute date differences yourself."
)

SYS_PREF = (
    "From the CONTEXT, extract every statement where the user expresses a taste, a preference, "
    "a habit or a dislike (what they like / love / prefer / usually do / hate). "
    "Return a bullet list: '- preference: verbatim quote (date if present)'. If none, write NONE."
)
SYS_ANSWER_PREF = SYS_ANSWER + (
    " The USER PREFERENCES below were extracted from the context: make a concrete recommendation "
    "for the question, aligned with these preferences. Do not reply 'no record' when preferences exist."
)

SYS_TABLE_KU = SYS_TABLE + (
    " When the same item takes different values over time, add a last column ACTUEL / PÉRIMÉ: "
    "ACTUEL for the latest value, PÉRIMÉ for every older value."
)
SYS_ANSWER_KU = SYS_ANSWER + " Only the ACTUEL row is true: never answer with a PÉRIMÉ value."


def qdate(q):
    return datetime.date.fromisoformat(q["question_date"][:10].replace("/", "-"))


def computed_block(tbl, q):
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


def ctx_of(q):
    home = tempfile.mkdtemp(prefix="v72_")
    env = dict(os.environ, ANIMA_HOME=home)
    try:
        rows = []
        for sid, date, sess in zip(q["haystack_session_ids"], q["haystack_dates"], q["haystack_sessions"]):
            tours = [{"role": t.get("role", "user"), "texte": (t.get("content") or "")} for t in sess]
            rows.append(json.dumps({"id": sid, "date": date[:10].replace("/", "-"), "titre": "", "tours": tours},
                                   ensure_ascii=False))
        f = Path(home) / "s.jsonl"
        f.write_text("\n".join(rows))
        subprocess.run([ANIMA, "session", "import", str(f)], env=env, capture_output=True, timeout=180)
        qd = q["question_date"][:10].replace("/", "-")
        p = subprocess.run([ANIMA, "contexte", q["question"], "--large", "--today", qd],
                           env=env, capture_output=True, timeout=180)
        return p.stdout.decode() if isinstance(p.stdout, bytes) else p.stdout
    finally:
        shutil.rmtree(home, ignore_errors=True)


def run_one(qi):
    q = D[qi]
    t = q["question_type"]
    ctx = ctx_of(q)
    log = {"qi": qi, "type": t, "question": q["question"], "gold": str(q.get("answer") or "")}
    if True:
        tbl = ask(SYS_TABLE, f"CONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 500)
        ans = ask(SYS_ANSWER, f"EVIDENCE TABLE:\n{tbl}\n\nCONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 80)
    elif t == "multi-session":
        tbl = ask(SYS_TABLE_MS, f"CONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 600)
        log["tbl_len"] = len(tbl)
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
    log.update({"ans": str(ans)[:300], "j": j, "bg": str(o)[:60], "ctx_len": len(ctx)})
    return log


def main():
    n = int(sys.argv[1]) if len(sys.argv) > 1 else 0
    L = [json.loads(l) for l in open(HERE / "logs_core_v68.jsonl") if l.strip()]
    echecs = sorted(int(x["qi"]) for x in L if x["j"] == 0)
    if n:
        echecs = echecs[:n]
    out = HERE / "remedes_v72_base_res.jsonl"
    faits = set()
    if out.exists():
        for l in open(out):
            try:
                faits.add(json.loads(l)["qi"])
            except Exception:
                pass
    todo = [x for x in echecs if x not in faits]
    print(f"échecs v68 : {len(echecs)} | à faire : {len(todo)}")
    from collections import Counter
    res = Counter()
    with ThreadPoolExecutor(max_workers=6) as ex:
        for r in ex.map(run_one, todo):
            with open(out, "a") as f:
                f.write(json.dumps(r, ensure_ascii=False) + "\n")
            res[(r["type"], r["j"])] += 1
            print(f"qi{r['qi']} {r['type']} j={r['j']} | {r['question'][:70]}")
    gagnes = sum(1 for l in open(out) if json.loads(l)["j"] == 1) if out.exists() else 0
    tot = sum(1 for l in open(out)) if out.exists() else 0
    print(f"BASE v72 (contexte actuel, sans remède) sur échecs v68 : {gagnes} / {tot} récupérés → {420 + gagnes}/500 = {100 * (420 + gagnes) / 500:.1f} % (projeté)")


if __name__ == "__main__":
    main()

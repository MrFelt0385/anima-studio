#!/usr/bin/env python3
"""v59 — le levier rappel : même banc v57 (tableau + réponse), mais contexte ÉLARGI
(k sessions 5→12, lignes BM25 30→80, pièces 20→50, obs 3056→4000) sur les échecs
restants après v58. Journalise dans logs_recall_v59.jsonl.
"""
import importlib.util, json, re, datetime, sys
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("v42", HERE / "bench_v42_e10.py")
v42 = importlib.util.module_from_spec(spec); spec.loader.exec_module(v42)
m = v42.m
ask = v42.ask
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


def build_ctx_wide(q, obs_raw, k=12, nlines=80, topn=50, obs_cap=4000):
    lines, docs, df, n, avgdl = m.prep_lme(q)
    ii = m.bm25_idx(docs, df, n, avgdl, q["question"], nlines, expand=5)
    sids = q["haystack_session_ids"]
    line_sess = []
    for si, s in enumerate(q["haystack_sessions"]):
        line_sess += [sids[si]] * len(s)
    top_sids = m.select_sids(q, ii, line_sess, w=0.5, k=k)
    top = m.sessions_block(q, top_sids)
    obs = m.compact(obs_raw, q)[:obs_cap]
    rec, _ = m.recent_lme(q)
    olines = [l for l in obs.split("\n") if l.strip()]
    rappel = "\n".join(olines[-3:]) if olines else ""
    top_lines = [lines[i] for i in ii[:topn]]
    top_lines = sorted(top_lines, key=lambda l: l[:10], reverse=True)
    pieces = "\n".join("- " + l for l in top_lines)
    ctx = ("## THEME — OBSERVATIONS (dates, priorite, J-N)\n" + obs
           + "\n\n## LE LEVIER — REPERES DE TEMPS\n" + m.fulcrum(q)
           + "\n\n## VOIX FINE — SESSIONS RECENTES (texte exact, roles)\n" + rec
           + "\n\n## ECHOS — SESSIONS RETROUVEES (texte integral, roles)\n" + top
           + "\n\n## PIECES — lignes retrouvees (du plus recent au plus ancien)\n" + pieces
           + "\n\n## COLONNES D'ANGLE — les 3 derniers reperes (rappel)\n" + rappel)

    def _f(mo):
        d = mo.group(0)
        try:
            return f"{d}[j{datetime.date.fromisoformat(d).toordinal()}]"
        except Exception:
            return d
    ctx = re.sub(r"\b\d{4}-\d{2}-\d{2}\b", _f, ctx)
    ctx = "Note : chaque date porte son numero de jour [jN] ; l'ecart en jours entre deux dates = j2 - j1.\n\n" + ctx
    return ctx


def run_one(qi):
    q = m.D[qi]
    obs = (OBS / f"q{qi}.txt").read_text()
    ctx = build_ctx_wide(q, obs)
    tbl = ask(SYS_TABLE, f"CONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 500)
    ans = ask(SYS_ANSWER, f"EVIDENCE TABLE:\n{tbl}\n\nCONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 70)
    jp = m.JP.prompt_for(q["question_type"], q["question"], str(q.get("answer") or ""), ans)
    o = ask("", jp, 5)
    j = 1 if ("yes" in o.lower() and "no" not in o.lower()) else 0
    return {"qi": qi, "type": q["question_type"], "question": q["question"],
            "gold": str(q.get("answer") or ""), "ans": str(ans)[:300], "j": j,
            "juge_brut": str(o)[:80], "ctx_len": len(ctx), "table": tbl[:1200]}


def main():
    fails = json.load(open(HERE / "fail_v57_deepseek.json"))
    rec = {json.loads(l)["qi"] for l in open(HERE / "logs_remedes_v58.jsonl") if json.loads(l)["j"]}
    rest = [q for q in fails if q not in rec]
    print("échecs restants:", len(rest))
    out = open(HERE / "logs_recall_v59.jsonl", "w")
    res = []
    with ThreadPoolExecutor(max_workers=8) as ex:
        for i, r in enumerate(ex.map(run_one, rest), 1):
            res.append(r)
            out.write(json.dumps(r, ensure_ascii=False) + "\n"); out.flush()
            if i % 10 == 0:
                print(f"{i}/{len(rest)} — {sum(x['j'] for x in res)}/{len(res)} récupérés", flush=True)
    out.close()
    ok = sum(x["j"] for x in res)
    by = {}
    for x in res:
        d = by.setdefault(x["type"], [0, 0]); d[0] += x["j"]; d[1] += 1
    for k, (a, n) in sorted(by.items()):
        print(f"  {k:26s} {a}/{n}")
    print(f"TOTAL rappel élargi : {ok}/{len(res)} récupérés → score projeté {407 + 12 + ok}/500 = {(419 + ok) / 500:.3f}")
    print("coût :", round(v42.USAGE.get("cost", 0), 4), "$")


if __name__ == "__main__":
    main()

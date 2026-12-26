#!/usr/bin/env python3
"""v37 — diagnostic : même pipeline que v34 (SEL5+T), mais on JOURNALISE tout
par question pour pouvoir faire l'autopsie des échecs.

Écrit dans diag_v38/ :
  rows.jsonl        une ligne par question (qi, type, j, juge brut, ans, couverture, tailles)
  ctx/q<qi>.txt     le contexte exact envoyé au lecteur (60 ko)
  obs/q<qi>.txt     la sortie d'observation brute (avant compactage)
  juge/q<qi>.txt    le prompt du juge et sa réponse brute

Usage : python3 bench_v37_diag.py [N_PAR_TYPE] [SEED]
"""
import importlib.util, json, sys, random
from pathlib import Path
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("b34", HERE / "bench_v34_s_sel5_t.py")
m = importlib.util.module_from_spec(spec); spec.loader.exec_module(m)

OUT = HERE / "diag_v38"

SYS_T2 = (m.SYS_T + " COUNTING questions (how many, how many times): find every session that mentions the thing, "
          "list them one by one with their date, number them, then give the total — never estimate from memory. "
          "CONFLICTING statements: compare the dates of the two statements, use the one with the LATEST date, and say that date. "
          "PREFERENCE questions (what would the user prefer / like): the answer is what the user said they like, prefer or did before — "
          "search the context for it and answer; never answer 'no record' unless the context truly contains nothing about the user's taste. "
          "TIME arithmetic: write the event date, the question date, the subtraction, then the result.")

for sub in ("ctx", "obs", "juge"):
    (OUT / sub).mkdir(parents=True, exist_ok=True)


def gold_stats(q, top, blk):
    sids = q["haystack_session_ids"]
    gold = set(q.get("answer_session_ids") or [])
    in_top = bool(gold & set(top))
    body_in = False
    for si, sid in enumerate(sids):
        if sid in gold:
            body = "\n".join(f"{t.get('role','?')}: {t.get('content') or ''}" for t in q["haystack_sessions"][si])
            if body[:800] in blk:
                body_in = True
                break
    return {"gold_in_top5": in_top, "gold_body_in_ctx": body_in, "n_gold": len(gold)}


def run(q):
    qi = m.QINDEX[id(q)]
    obs_raw = m.compress(m.flat(q))
    lines, docs, df, n, avgdl = m.prep_lme(q)
    ii = m.bm25_idx(docs, df, n, avgdl, q["question"], 30, expand=5)
    sids = q["haystack_session_ids"]
    line_sess = []
    for si, s in enumerate(q["haystack_sessions"]):
        line_sess += [sids[si]] * len(s)
    top_sids = m.select_sids(q, ii, line_sess, w=0.5, k=5)
    top = m.sessions_block(q, top_sids)
    obs = m.compact(obs_raw, q)[:3056]
    rec, _ = m.recent_lme(q)
    olines = [l for l in obs.split("\n") if l.strip()]
    rappel = "\n".join(olines[-3:]) if olines else ""
    ctx = ("## THEME — OBSERVATIONS (dates, priorite, J-N)\n" + obs
           + "\n\n## LE LEVIER — REPERES DE TEMPS\n" + m.fulcrum(q)
           + "\n\n## VOIX FINE — SESSIONS RECENTES (texte exact, roles)\n" + rec
           + "\n\n## ECHOS — SESSIONS RETROUVEES (texte integral, roles)\n" + top
           + "\n\n## COLONNES D'ANGLE — les 3 derniers reperes (rappel)\n" + rappel)
    ans = m.raw_ask(SYS_T2, f"CONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 70)
    jprompt = m.JP.prompt_for(q["question_type"], q["question"], str(q.get("answer") or ""), ans)
    o = m.raw_ask("", jprompt, 5)
    j = 1 if ("yes" in o.lower() and "no" not in o.lower()) else 0

    (OUT / "ctx" / f"q{qi}.txt").write_text(ctx)
    (OUT / "obs" / f"q{qi}.txt").write_text(obs_raw)
    (OUT / "juge" / f"q{qi}.txt").write_text("PROMPT:\n" + jprompt + "\n\nREPONSE BRUTE:\n" + str(o))

    row = {"qi": qi, "type": q["question_type"], "j": j, "juge_brut": str(o)[:120],
           "ans": str(ans)[:200], "gold": str(q.get("answer") or "")[:200],
           "n_top": len(top_sids), "top": top_sids[:5], "gold_sids": q.get("answer_session_ids"),
           "ctx_len": len(ctx), "obs_len": len(obs_raw), "ctx_sha": hash(ctx) & 0xFFFFFF}
    row.update(gold_stats(q, top_sids, top))
    return row


def main():
    per_type = int(sys.argv[1]) if len(sys.argv) > 1 else 20
    seed = int(sys.argv[2]) if len(sys.argv) > 2 else 42
    by = defaultdict(list)
    for qi, q in enumerate(m.D):
        by[q["question_type"]].append(qi)
    rng = random.Random(seed)
    sample = []
    for t in sorted(by):
        sample += rng.sample(by[t], min(per_type, len(by[t])))
    sample.sort()
    print(f"Échantillon : {len(sample)} questions ({per_type}/type, seed {seed})", flush=True)
    rl = open(OUT / "rows.jsonl", "a")
    out = []
    with ThreadPoolExecutor(max_workers=8) as ex:
        for i, r in enumerate(ex.map(run, [m.D[q] for q in sample]), 1):
            out.append(r)
            rl.write(json.dumps(r, ensure_ascii=False) + "\n"); rl.flush()
            if i % 10 == 0:
                print(f"… {i}/{len(sample)}", flush=True)
    rl.close()
    j = sum(r["j"] for r in out)
    print(f"GLOBAL : {j}/{len(out)} = {j/len(out):.3f}")
    print(f"couverture session : {sum(r['gold_in_top5'] for r in out)}/{len(out)} ; corps en contexte : {sum(r['gold_body_in_ctx'] for r in out)}/{len(out)}")
    print(f"écrit : {OUT}/rows.jsonl")


if __name__ == "__main__":
    main()

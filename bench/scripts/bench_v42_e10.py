#!/usr/bin/env python3
"""v41 — E1-9 : E1-8 + chaque date porte son numero de jour [jN] (ordinal) ;
l'arithmetique devient une soustraction de deux entiers, plus un calcul de calendrier.
Inspiration : les 10 modeles — le calcul sort du lecteur.

Usage : python3 bench_v41_jours.py [TAG]
Ecrit bench_v41_<TAG>.jsonl

(orig) v40 — E1-8 « table des pièces » : le contexte SEL5+T + un bloc déterministe de
lignes-retrouvées (top-20 BM25 sur le haystack), trié du plus récent au plus ancien,
chacune avec sa date et son rôle. Teste l'idée des 10 modèles : rendre le
« constat » trivial (la date et la citation visibles), sans toucher au lecteur.

Usage : python3 bench_v40_pieces.py [TAG]
Écrit bench_v40_<TAG>.jsonl
"""
import importlib.util, json, ssl, sys, random, urllib.request, threading
from pathlib import Path
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("b34", HERE / "bench_v34_s_sel5_t.py")
m = importlib.util.module_from_spec(spec); spec.loader.exec_module(m)

OBS_DIR = HERE / "diag_v38" / "obs"
import sys as _s
_s.path.insert(0, str(HERE))
import pilote_v2_deepseek as V

_lock = threading.Lock()
USAGE = {"prompt": 0, "completion": 0, "cost": 0.0, "calls": 0}


def ask(system, user, mt=70):
    msgs = ([{"role": "system", "content": system}] if system else []) + [{"role": "user", "content": user}]
    payload = {"model": V.MODEL, "temperature": 0, "max_tokens": mt,
               "reasoning": {"enabled": False}, "messages": msgs}
    req = urllib.request.Request(V.BASE + "/chat/completions", data=json.dumps(payload).encode(),
                                 headers={"Content-Type": "application/json",
                                          "Authorization": "Bearer " + V.KEY})
    for a in (1, 2):
        try:
            r = json.load(urllib.request.urlopen(req, timeout=180, context=V.CTX))
            u = r.get("usage") or {}
            with _lock:
                USAGE["prompt"] += u.get("prompt_tokens", 0)
                USAGE["completion"] += u.get("completion_tokens", 0)
                USAGE["cost"] += u.get("cost", 0) or 0.0
                USAGE["calls"] += 1
            return (r["choices"][0]["message"].get("content") or "").strip()
        except Exception:
            if a == 2:
                return ""


SYS_T2 = (m.SYS_T + " COUNTING questions (how many, how many times): find every session that mentions the thing, "
          "list them one by one with their date, number them, then give the total — never estimate from memory. "
          "CONFLICTING statements: compare the dates of the two statements, use the one with the LATEST date, and say that date. "
          "PREFERENCE questions (what would the user prefer / like): the answer is what the user said they like, prefer or did before — "
          "search the context for it and answer; never answer 'no record' unless the context truly contains nothing about the user's taste. "
          "TIME arithmetic: write the event date, the question date, the subtraction, then the result.")

def build_ctx(q, obs_raw):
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
    top_lines = [lines[i] for i in ii[:20]]
    top_lines = sorted(top_lines, key=lambda l: l[:10], reverse=True)
    pieces = "\n".join("- " + l for l in top_lines)
    ctx = ("## THEME — OBSERVATIONS (dates, priorite, J-N)\n" + obs
           + "\n\n## LE LEVIER — REPERES DE TEMPS\n" + m.fulcrum(q)
           + "\n\n## VOIX FINE — SESSIONS RECENTES (texte exact, roles)\n" + rec
           + "\n\n## ECHOS — SESSIONS RETROUVEES (texte integral, roles)\n" + top
           + "\n\n## PIECES — lignes retrouvees (du plus recent au plus ancien)\n" + pieces
           + "\n\n## COLONNES D'ANGLE — les 3 derniers reperes (rappel)\n" + rappel)
    import re as _re, datetime as _dt
    def _f(mo):
        d = mo.group(0)
        try:
            return f"{d}[j{_dt.date.fromisoformat(d).toordinal()}]"
        except Exception:
            return d
    ctx = _re.sub(r"\b\d{4}-\d{2}-\d{2}\b", _f, ctx)
    ctx = "Note : chaque date porte son numero de jour [jN] ; l'ecart en jours entre deux dates = j2 - j1.\n\n" + ctx
    return ctx, top_sids, top


def run(args):
    q, obs_raw = args
    qi = m.QINDEX[id(q)]
    ctx, top_sids, top = build_ctx(q, obs_raw)
    ans = ask(SYS_T2, f"CONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 70)
    jprompt = m.JP.prompt_for(q["question_type"], q["question"], str(q.get("answer") or ""), ans)
    o = ask("", jprompt, 5)
    j = 1 if ("yes" in o.lower() and "no" not in o.lower()) else 0
    return {"qi": qi, "type": q["question_type"], "j": j, "juge_brut": str(o)[:100],
            "ans": str(ans)[:200], "gold": str(q.get("answer") or "")[:200], "ctx_len": len(ctx)}


def main():
    tag = sys.argv[1] if len(sys.argv) > 1 else "A"
    n_passes = 1
    per_type = 20
    seed = 42
    by = defaultdict(list)
    for qi, q in enumerate(m.D):
        by[q["question_type"]].append(qi)
    rng = random.Random(seed)
    sample = []
    for t in sorted(by):
        sample += rng.sample(by[t], min(per_type, len(by[t])))
    sample.sort()
    missing = [qi for qi in sample if not (OBS_DIR / f"q{qi}.txt").exists()]
    if missing:
        print("obs manquantes pour", len(missing), "questions :", missing[:20])
        return
    obs = {qi: (OBS_DIR / f"q{qi}.txt").read_text() for qi in sample}
    for p in range(n_passes):
        before = USAGE["cost"]
        out = []
        with ThreadPoolExecutor(max_workers=8) as ex:
            for i, r in enumerate(ex.map(run, [(m.D[qi], obs[qi]) for qi in sample]), 1):
                out.append(r)
                if i % 30 == 0:
                    print(f"pass {p + 1} … {i}/{len(sample)}", flush=True)
        with open(HERE / f"bench_v42_{tag}.jsonl", "w") as f:
            for r in out:
                f.write(json.dumps(r, ensure_ascii=False) + "\n")
        j = sum(r["j"] for r in out)
        print(f"pass {p + 1} : {j}/{len(out)} = {j / len(out):.3f} | coût {USAGE['cost'] - before:.3f} $", flush=True)
    print(f"TOTAL : {USAGE['calls']} appels, {USAGE['prompt']} in, {USAGE['completion']} out, {USAGE['cost']:.3f} $")


if __name__ == "__main__":
    main()

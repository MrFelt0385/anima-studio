#!/usr/bin/env python3
"""Ablation du paquet de réveil — où passent les +23 points ?

Mêmes 100 questions LongMemEval appariées que bench_compaction_note.py.
Pour chaque question : résumé de compaction (same SYS_COMPACT), puis le paquet
complet et cinq versions « moins une section » (leave-one-out) :

  FULL      les 5 sections
  -THEME    sans THEME — OBSERVATIONS
  -LEVIER   sans LE LEVIER — REPERES DE TEMPS
  -VOIX     sans VOIX FINE — SESSIONS RECENTES
  -ECHOS    sans ECHOS — lignes brutes
  -RAPPEL   sans COLONNES D'ANGLE — les 3 derniers repères

Chaque bras = lecture + juge officiel ; apparié, McNemar exact vs FULL.
Résultats par question dans resultats/bench_ablation_paquet_100.jsonl.
"""
import json, math, re, sys, time, importlib.util
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent
_spec = importlib.util.spec_from_file_location("bcn", HERE / "bench_compaction_note.py")
bcn = importlib.util.module_from_spec(_spec); _spec.loader.exec_module(bcn)

raw_ask = bcn.raw_ask; ask = bcn.ask; D = bcn.D
compact = bcn.compact; flat = bcn.flat; compress = bcn.compress
SYS_COMPACT = bcn.SYS_COMPACT; judge = bcn.judge
recent_lme = bcn.recent_lme; fulcrum = bcn.fulcrum
prep_lme = bcn.prep_lme; bm = bcn.bm

SECTIONS = ["THEME", "LEVIER", "VOIX", "ECHOS", "RAPPEL"]
HEAD = {
    "THEME": "## THEME — OBSERVATIONS (dates, priorite, J-N)\n",
    "LEVIER": "## LE LEVIER — REPERES DE TEMPS\n",
    "VOIX": "## VOIX FINE — SESSIONS RECENTES (texte exact, roles)\n",
    "ECHOS": "## ECHOS — lignes brutes\n",
    "RAPPEL": "## COLONNES D'ANGLE — les 3 derniers reperes (rappel)\n",
}


def sections(q, obs):
    lines, docs, df, n, avgdl = prep_lme(q)
    ii = bm(docs, df, n, avgdl, q["question"], 6, expand=5)
    top = "\n".join(lines[i] for i in ii)
    ob = compact(obs, q)[:3056]
    rec, _ = recent_lme(q)
    ful = fulcrum(q)
    olines = [l for l in ob.split("\n") if l.strip()]
    rappel = "\n".join(olines[-3:]) if olines else ""
    body = {"THEME": ob, "LEVIER": ful, "VOIX": rec, "ECHOS": top, "RAPPEL": rappel}
    return {k: HEAD[k] + body[k] for k in SECTIONS}


def run(q):
    text = flat(q)
    summary = raw_ask(SYS_COMPACT, text[:60000], 500)
    only = "## RESUME DE LA CONVERSATION (apres compaction)\n" + summary
    obs = compress(text)
    sec = sections(q, obs)
    arms = {}
    for drop in [None] + SECTIONS:
        keys = [k for k in SECTIONS if k != drop]
        paquet = "\n\n".join(sec[k] for k in keys)
        cx = only + "\n\n" + paquet
        ans = ask(cx, q["question"])
        arms["FULL" if drop is None else "-" + drop] = judge(q, ans)
    return {"id": str(q.get("question_id") or ""), "type": q["question_type"], "arms": arms}


def mcnemar(b, c_):
    disc = b + c_
    if not disc:
        return 1.0
    p = sum(math.comb(disc, k) for k in range(0, min(b, c_) + 1)) / (2 ** disc) * 2
    return min(1.0, p)


if __name__ == "__main__":
    N = int(sys.argv[1]) if len(sys.argv) > 1 else 100
    SAMPLE = D[::5][:N]
    outp = HERE / "resultats" / f"bench_ablation_paquet_{N}.jsonl"
    outp.parent.mkdir(exist_ok=True)
    t0 = time.time()
    print(f"Ablation du paquet de réveil — {len(SAMPLE)} questions · 6 bras", flush=True)
    out = []
    with ThreadPoolExecutor(max_workers=10) as ex:
        for i, r in enumerate(ex.map(run, SAMPLE), 1):
            out.append(r)
            with open(outp, "a", encoding="utf-8") as f:
                f.write(json.dumps(r, ensure_ascii=False) + "\n")
            if i % 10 == 0:
                print(f"… {i}/{len(SAMPLE)} ({time.time()-t0:.0f}s)", flush=True)
    arms = ["FULL"] + ["-" + k for k in SECTIONS]
    n = len(out)
    print("=== Taux par bras ===")
    for a in arms:
        k = sum(r["arms"][a] for r in out)
        print(f"  {a:8s} : {k/n:.3f} ({k}/{n})")
    print("=== Par type ===")
    per = {}
    for r in out:
        per.setdefault(r["type"], []).append(r)
    for t in sorted(per):
        rs = per[t]; nn = len(rs)
        row = " · ".join(f"{a} {sum(x['arms'][a] for x in rs)/nn:.2f}" for a in arms)
        print(f"  {t:26s} n={nn:3d} · {row}")
    print("=== Ablation : FULL vs sans section (McNemar exact) ===")
    for a in arms[1:]:
        bp = sum(1 for r in out if r["arms"]["FULL"] == 1 and r["arms"][a] == 0)
        cm = sum(1 for r in out if r["arms"]["FULL"] == 0 and r["arms"][a] == 1)
        p = mcnemar(bp, cm)
        print(f"  FULL vs {a:8s} : FULL seul gagne +{bp} / {a} seul gagne +{cm} · p = {p:.4f}")
    print(f"  durée : {time.time()-t0:.0f}s")
    (HERE / "resultats" / f"bench_ablation_paquet_{N}_sortie.json").write_text(
        json.dumps({"n": n, "arms": arms,
                    "taux": {a: sum(r["arms"][a] for r in out)/n for a in arms},
                    "par_type": {t: {a: sum(x["arms"][a] for x in rs)/len(rs) for a in arms} for t, rs in per.items()}},
                   ensure_ascii=False, indent=1))

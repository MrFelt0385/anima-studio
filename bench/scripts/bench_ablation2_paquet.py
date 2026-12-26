#!/usr/bin/env python3
"""Ablation 2 — paquet allégé (−ECHOS −RAPPEL en même temps) et poids du LEVIER.

Deuxième échantillon LongMemEval, jamais vu : D[1::5] (100 questions), apparié.
Mêmes fonctions que bench_ablation_paquet.py (sections identiques, même juge).

Bras :
  FULL        THEME + LEVIER + VOIX + ECHOS + RAPPEL
  LIGHT       THEME + LEVIER + VOIX                (= −ECHOS −RAPPEL)
  LIGHT-LEV   THEME + VOIX                        (que vaut LEVIER dans LIGHT ?)
  LIGHT-THE   LEVIER + VOIX                        (comparaison)
  LIGHT-VOI   THEME + LEVIER                       (LEVIER reste-t-il seul ?)
  FULL-LEV    sans LEVIER, paquet complet          (poids de LEVIER dans FULL)
  FULL-THE    sans THEME, paquet complet

Question posée : le retrait simultané d'ECHOS et RAPPEL ne coûte-t-il rien, et
LEVIER pèse-t-il davantage dans le paquet allégé que dans le complet ?
"""
import json, importlib.util, math, sys, time
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent
_s = importlib.util.spec_from_file_location("bap", HERE / "bench_ablation_paquet.py")
bap = importlib.util.module_from_spec(_s); _s.loader.exec_module(bap)
bcn = bap.bcn
raw_ask = bcn.raw_ask; ask = bcn.ask; D = bcn.D
flat = bcn.flat; compress = bcn.compress; judge = bcn.judge
SYS_COMPACT = bcn.SYS_COMPACT
sections = bap.sections
SECTIONS = bap.SECTIONS

LIGHT_KEYS = ["THEME", "LEVIER", "VOIX"]
ARMS = {
    "FULL": SECTIONS,
    "LIGHT": LIGHT_KEYS,
    "LIGHT-LEV": ["THEME", "VOIX"],
    "LIGHT-THE": ["LEVIER", "VOIX"],
    "LIGHT-VOI": ["THEME", "LEVIER"],
    "FULL-LEV": ["THEME", "VOIX", "ECHOS", "RAPPEL"],
    "FULL-THE": ["LEVIER", "VOIX", "ECHOS", "RAPPEL"],
}


def run(q):
    text = flat(q)
    summary = raw_ask(SYS_COMPACT, text[:60000], 500)
    only = "## RESUME DE LA CONVERSATION (apres compaction)\n" + summary
    obs = compress(text)
    sec = sections(q, obs)
    arms = {}
    for name, keys in ARMS.items():
        paquet = "\n\n".join(sec[k] for k in keys)
        arms[name] = judge(q, ask(only + "\n\n" + paquet, q["question"]))
    return {"id": str(q.get("question_id") or ""), "type": q["question_type"], "arms": arms}


def mcnemar(b, c_):
    disc = b + c_
    if not disc:
        return 1.0
    p = sum(math.comb(disc, k) for k in range(0, min(b, c_) + 1)) / (2 ** disc) * 2
    return min(1.0, p)


def compare(out, a, b):
    bp = sum(1 for r in out if r["arms"][a] == 1 and r["arms"][b] == 0)
    cm = sum(1 for r in out if r["arms"][a] == 0 and r["arms"][b] == 1)
    return bp, cm, mcnemar(bp, cm)


if __name__ == "__main__":
    N = int(sys.argv[1]) if len(sys.argv) > 1 else 100
    SAMPLE = D[1::5][:N]
    outp = HERE / "resultats" / f"bench_ablation2_paquet_{N}.jsonl"
    outp.parent.mkdir(exist_ok=True)
    t0 = time.time()
    print(f"Ablation 2 (échantillon D[1::5]) — {len(SAMPLE)} questions · {len(ARMS)} bras", flush=True)
    out = []
    with ThreadPoolExecutor(max_workers=10) as ex:
        for i, r in enumerate(ex.map(run, SAMPLE), 1):
            out.append(r)
            with open(outp, "a", encoding="utf-8") as f:
                f.write(json.dumps(r, ensure_ascii=False) + "\n")
            if i % 10 == 0:
                print(f"… {i}/{len(SAMPLE)} ({time.time()-t0:.0f}s)", flush=True)
    n = len(out)
    print("=== Taux par bras ===")
    for a in ARMS:
        k = sum(r["arms"][a] for r in out)
        print(f"  {a:10s} : {k/n:.3f} ({k}/{n})")
    print("=== Par type ===")
    per = {}
    for r in out:
        per.setdefault(r["type"], []).append(r)
    for t in sorted(per):
        rs = per[t]; nn = len(rs)
        row = " · ".join(f"{a} {sum(x['arms'][a] for x in rs)/nn:.2f}" for a in ARMS)
        print(f"  {t:26s} n={nn:3d} · {row}")
    print("=== Comparaisons appariées (McNemar exact) ===")
    for a, b in [("FULL", "LIGHT"), ("LIGHT", "LIGHT-LEV"), ("LIGHT", "LIGHT-THE"),
                 ("LIGHT", "LIGHT-VOI"), ("FULL", "FULL-LEV"), ("FULL", "FULL-THE")]:
        bp, cm, p = compare(out, a, b)
        print(f"  {a} vs {b} : {a} seul gagne +{bp} / {b} seul gagne +{cm} · p = {p:.4f}")
    print("=== Poids du LEVIER : delta dans LIGHT vs delta dans FULL ===")
    r_ = lambda a: sum(r["arms"][a] for r in out) / n
    d_light = r_("LIGHT") - r_("LIGHT-LEV"); d_full = r_("FULL") - r_("FULL-LEV")
    print(f"  gain LEVIER dans LIGHT : {d_light:+.3f}  · dans FULL : {d_full:+.3f}  · écart : {d_light-d_full:+.3f}")
    print(f"  durée : {time.time()-t0:.0f}s")
    (HERE / "resultats" / f"bench_ablation2_paquet_{N}_sortie.json").write_text(
        json.dumps({"n": n, "sample": "D[1::5]", "taux": {a: r_(a) for a in ARMS},
                    "delta_levier_light": d_light, "delta_levier_full": d_full,
                    "par_type": {t: {a: sum(x["arms"][a] for x in rs)/len(rs) for a in ARMS} for t, rs in per.items()}},
                   ensure_ascii=False, indent=1))

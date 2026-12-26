#!/usr/bin/env python3
"""Ablation 4 — échange THEME ↔ ECHOS sur une quatrième tranche (D[3::5], 100 q).

Question : ECHOS (~330 t de lignes brutes BM25) peut-il remplacer THEME (≤ 3 056 car.)
dans le paquet allégé, à coût moindre ?

  FULL   THEME + LEVIER + VOIX + ECHOS + RAPPEL
  LIGHT  THEME + LEVIER + VOIX            (paquet retenu)
  SWAP   LEVIER + VOIX + ECHOS            (THEME remplacé par ECHOS)
  MINI   LEVIER + VOIX                    (ni THEME ni ECHOS)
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

ARMS = {
    "FULL": SECTIONS,
    "LIGHT": ["THEME", "LEVIER", "VOIX"],
    "SWAP": ["LEVIER", "VOIX", "ECHOS"],
    "MINI": ["LEVIER", "VOIX"],
}


def run(q):
    text = flat(q)
    summary = raw_ask(SYS_COMPACT, text[:60000], 500)
    only = "## RESUME DE LA CONVERSATION (apres compaction)\n" + summary
    obs = compress(text)
    sec = sections(q, obs)
    arms = {}
    for name, keys in ARMS.items():
        arms[name] = judge(q, ask(only + "\n\n" + "\n\n".join(sec[k] for k in keys), q["question"]))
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
    SAMPLE = D[3::5][:N]
    outp = HERE / "resultats" / f"bench_ablation4_swap_{N}.jsonl"
    outp.parent.mkdir(exist_ok=True)
    t0 = time.time()
    print(f"Ablation 4 — échange THEME↔ECHOS (échantillon D[3::5]) — {len(SAMPLE)} questions · {len(ARMS)} bras", flush=True)
    out = []
    with ThreadPoolExecutor(max_workers=10) as ex:
        for i, r in enumerate(ex.map(run, SAMPLE), 1):
            out.append(r)
            with open(outp, "a", encoding="utf-8") as f:
                f.write(json.dumps(r, ensure_ascii=False) + "\n")
            if i % 10 == 0:
                print(f"… {i}/{len(SAMPLE)} ({time.time()-t0:.0f}s)", flush=True)
    n = len(out)
    r_ = lambda a: sum(r["arms"][a] for r in out) / n
    print("=== Taux par bras ===")
    for a in ARMS:
        k = sum(r["arms"][a] for r in out)
        print(f"  {a:8s} : {k/n:.3f} ({k}/{n})")
    print("=== Par type ===")
    per = {}
    for r in out:
        per.setdefault(r["type"], []).append(r)
    for t in sorted(per):
        rs = per[t]; nn = len(rs)
        print(f"  {t:26s} n={nn:3d} · " + " · ".join(f"{a} {sum(x['arms'][a] for x in rs)/nn:.2f}" for a in ARMS))
    print("=== Comparaisons appariées (McNemar exact) ===")
    for a, b in [("LIGHT", "SWAP"), ("SWAP", "MINI"), ("LIGHT", "MINI"), ("FULL", "LIGHT")]:
        bp, cm, p = compare(out, a, b)
        print(f"  {a} vs {b} : {a} seul gagne +{bp} / {b} seul gagne +{cm} · p = {p:.4f}")
    print(f"  durée : {time.time()-t0:.0f}s")
    (HERE / "resultats" / f"bench_ablation4_swap_{N}_sortie.json").write_text(
        json.dumps({"n": n, "sample": "D[3::5]", "taux": {a: r_(a) for a in ARMS}},
                   ensure_ascii=False, indent=1))

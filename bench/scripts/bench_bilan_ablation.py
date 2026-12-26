#!/usr/bin/env python3
"""Bilan chiffré des 5 tranches LongMemEval (500 questions, appariées par tranche).

Lit les jsonl des ablations 1-5, mappe les noms de bras, et calcule pour chaque
comparaison le total des discordances (A seul gagne / B seul gagne) et le
McNemar exact bidirectionnel poolé (2 * somme binomiale, borné à 1).
"""
import json, math
from pathlib import Path

HERE = Path(__file__).resolve().parent
R = HERE / "resultats"

SLICES = [
    ("t1 D[::5]",  "bench_ablation_paquet_100.jsonl", {"-THEME": "FULL-THE", "-LEVIER": "FULL-LEV",
                                                        "-VOIX": "FULL-VOI", "-ECHOS": "FULL-ECH", "-RAPPEL": "FULL-RAP"}),
    ("t2 D[1::5]", "bench_ablation2_paquet_100.jsonl", {}),
    ("t3 D[2::5]", "bench_ablation3_theme_100.jsonl", {}),
    ("t4 D[3::5]", "bench_ablation4_swap_100.jsonl", {"MINI": "LIGHT-THE"}),
    ("t5 D[4::5]", "bench_ablation5_final_100.jsonl", {}),
]


def load():
    data = {}
    for name, fn, mapping in SLICES:
        rows = [json.loads(l) for l in (R / fn).read_text().splitlines() if l.strip()]
        for r in rows:
            arms = {mapping.get(k, k): v for k, v in r["arms"].items()}
            r["arms"] = arms
        data[name] = rows
    return data


def mcnemar(b, c):
    d = b + c
    if not d:
        return 1.0
    return min(1.0, 2 * sum(math.comb(d, k) for k in range(0, min(b, c) + 1)) / (2 ** d))


def pool(data, a, b):
    """Compte les discordances A seul gagne / B seul gagne, tranche par tranche."""
    tot_b = tot_c = 0
    detail = []
    for s, rows in data.items():
        bp = sum(1 for r in rows if r["arms"].get(a) == 1 and r["arms"].get(b) == 0)
        cm = sum(1 for r in rows if r["arms"].get(a) == 0 and r["arms"].get(b) == 1)
        n = sum(1 for r in rows if a in r["arms"] and b in r["arms"])
        if n:
            tot_b += bp; tot_c += cm
            detail.append(f"{s.split()[0]} +{bp}/-{cm}")
    rows_n = sum(1 for s, rows in data.items() if any(a in r["arms"] and b in r["arms"] for r in rows))
    return tot_b, tot_c, mcnemar(tot_b, tot_c), detail


if __name__ == "__main__":
    data = load()
    print("=== Taux par tranche (bras présents) ===")
    for s, rows in data.items():
        n = len(rows)
        ks = [k for k in rows[0]["arms"] if all(k in r["arms"] for r in rows)]
        line = " · ".join(f"{k} {sum(r['arms'][k] for r in rows)/n:.3f}" for k in ks)
        print(f"  {s} (n={n}) : {line}")
    print("\n=== Comparaisons poolées (A contre B ; discordances A/B ; p exact) ===")
    pairs = [("LIGHT", "FULL"), ("LIGHT", "LIGHT-THE"), ("LIGHT", "LIGHT-LEV"), ("LIGHT", "LIGHT-VOI"),
             ("FULL", "FULL-THE"), ("FULL", "FULL-LEV"), ("FULL", "FULL-VOI"),
             ("FULL", "FULL-ECH"), ("FULL", "FULL-RAP"), ("FULL", "LIGHT-THE"), ("SWAP", "LIGHT"), ("SWAP", "LIGHT-THE")]
    for a, b in pairs:
        tb, tc, p, det = pool(data, a, b)
        if tb + tc == 0 and "aucun" not in det:
            pass
        print(f"  {a:9s} vs {b:10s} : +{tb}/-{tc}  ·  p = {p:.4f}  ·  [{' ; '.join(det)}]")

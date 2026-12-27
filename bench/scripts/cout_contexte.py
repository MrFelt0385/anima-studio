#!/usr/bin/env python3
"""Coût en tokens du contexte — ce que le moteur envoie face au full-context.

Lit un log de run (une ligne JSON par question, champ `ctx_len`) et le jeu
LongMemEval_S. Les tokens sont approximés par chars / 4 — la même règle des deux
côtés, donc seul le rapport compte.

    python3 bench/scripts/cout_contexte.py \
        --log bench/logs/logs_core_v68.jsonl \
        --dataset ~/Projects/memoire-anima/bench-publics/longmemeval_s_cleaned.json
"""
import argparse
import json
import statistics
import sys


def full_chars(q):
    n = 0
    for sess in q["haystack_sessions"]:
        for t in sess:
            c = t.get("content") or ""
            n += len(c) if isinstance(c, str) else len(json.dumps(c, ensure_ascii=False))
    return n


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--log", default="bench/logs/logs_core_v68.jsonl")
    ap.add_argument("--dataset", required=True)
    a = ap.parse_args()

    D = json.load(open(a.dataset))
    log = [json.loads(l) for l in open(a.log) if l.strip()]
    ctx = [r.get("ctx_len", 0) for r in log]
    full = [full_chars(q) for q in D]
    n = min(len(ctx), len(full))
    if n == 0:
        print("rien à comparer", file=sys.stderr)
        return 1
    score = sum(r.get("j", 0) for r in log) / max(len(log), 1)
    ctx_m, full_m = statistics.mean(ctx[:n]), statistics.mean(full[:n])
    part = ctx_m / full_m if full_m else 0
    print(f"{len(log)} questions · {a.log}")
    print(f"  score                    : {score:.3f} ({sum(r.get('j', 0) for r in log)}/{len(log)})")
    print(f"  contexte du moteur       : {ctx_m:,.0f} chars ≈ {ctx_m / 4:,.0f} tokens / question")
    print(f"  full-context (haystack)  : {full_m:,.0f} chars ≈ {full_m / 4:,.0f} tokens / question")
    print(f"  part du full-context     : {part * 100:.1f} % → {(1 - part) * 100:.1f} % de tokens en moins")
    return 0


if __name__ == "__main__":
    sys.exit(main())

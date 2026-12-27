#!/usr/bin/env python3
"""Coût en tokens du contexte — ce que le moteur envoie face au full-context.

Lit un log de run (une ligne JSON par question, champ `ctx_len`) et le jeu
LongMemEval_S. Deux estimations des tokens :
  - chars / 4 (règle simple, des deux côtés) ;
  - calibrée : chars / ratio où ratio est mesuré au tokenizer réel (tiktoken) sur un
    échantillon du haystack — l'approximation reste une approximation (le tokenizer
    du lecteur n'est pas le même), mais elle est ancrée sur le corpus.
`--prix-input` (dollars par million de tokens d'entrée) donne le coût par question.

    python3 bench/scripts/cout_contexte.py \\
        --log bench/logs/logs_core_v68.jsonl \\
        --dataset ~/Projects/memoire-anima/bench-publics/longmemeval_s_cleaned.json \\
        --prix-input 0.28
"""
import argparse
import json
import statistics
import sys


def full_text(q):
    morceaux = []
    for sess in q["haystack_sessions"]:
        for t in sess:
            c = t.get("content") or ""
            morceaux.append(c if isinstance(c, str) else json.dumps(c, ensure_ascii=False))
    return "\n".join(morceaux)


def full_chars(q):
    return len(full_text(q))


def ratio_tokens(D, tokenizer, echantillon):
    """chars / token mesuré sur les `echantillon` premières questions ; None si pas de tiktoken."""
    try:
        import tiktoken

        enc = tiktoken.get_encoding(tokenizer)
    except Exception:
        return None, None
    ech = D[:echantillon]
    chars = 0
    toks = 0
    for q in ech:
        s = full_text(q)
        chars += len(s)
        toks += len(enc.encode(s, disallowed_special=()))
    if toks == 0:
        return None, None
    return chars / toks, len(ech)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--log", default="bench/logs/logs_core_v68.jsonl")
    ap.add_argument("--dataset", required=True)
    ap.add_argument("--prix-input", type=float, default=None, help="dollars par million de tokens d'entrée")
    ap.add_argument("--tokenizer", default="cl100k_base")
    ap.add_argument("--echantillon", type=int, default=25)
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

    ratio, nn = ratio_tokens(D, a.tokenizer, a.echantillon)
    if ratio:
        ctx_t, full_t = ctx_m / ratio, full_m / ratio
        print(
            f"  calibré tiktoken ({a.tokenizer}, {nn} questions, {ratio:.2f} chars/token) : "
            f"contexte {ctx_t:,.0f} tokens · full {full_t:,.0f} tokens"
        )
        if a.prix_input is not None:
            cout_ctx = ctx_t / 1e6 * a.prix_input
            cout_full = full_t / 1e6 * a.prix_input
            print(
                f"  coût d'entrée à ${a.prix_input}/M : contexte ${cout_ctx:.4f} · full ${cout_full:.4f} "
                f"par question → ${cout_ctx * len(log):.2f} · ${cout_full * len(log):.2f} sur {len(log)} questions"
            )
    else:
        print("  calibré tiktoken         : non disponible (tiktoken absent) — chars/4 seul")
    return 0


if __name__ == "__main__":
    sys.exit(main())

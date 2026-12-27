#!/usr/bin/env python3
"""Open triangles in an Obsidian vault — propose wikilinks by triadic closure.

Reads every .md file, builds the undirected graph from [[wikilinks]], and for each
pair of notes that is NOT linked yet but shares at least --min common neighbours,
prints the pair ranked by the number of common neighbours. Read-only: nothing is
written into the vault.

    python3 scripts/vault_triangles.py --vault ~/vault --min 5 --md proposals.md
"""
import argparse
import os
import re
import sys
import unicodedata
from collections import defaultdict

LINK = re.compile(r"\[\[([^\]|#]+)(?:#[^\]|]*)?(?:\|[^\]]*)?\]")


def nfc(s: str) -> str:
    """macOS stores names in NFD, the notes write them in NFC: compare on NFC."""
    return unicodedata.normalize("NFC", s).strip()


def scan(vault: str):
    notes = {}
    for root, dirs, files in os.walk(vault):
        dirs[:] = [d for d in dirs if not d.startswith(".")]
        for f in files:
            if f.endswith(".md"):
                path = os.path.join(root, f)
                with open(path, encoding="utf-8", errors="ignore") as fh:
                    notes[os.path.splitext(os.path.relpath(path, vault))[0]] = fh.read()
    return notes


def build(notes):
    """Build the undirected graph; returns (adjacency, unresolved link count)."""
    by_key = {nfc(k): k for k in notes}
    by_base = defaultdict(list)
    for key in notes:
        by_base[nfc(os.path.basename(key))].append(key)
    adj = defaultdict(set)
    unresolved = 0
    for key, text in notes.items():
        for m in LINK.finditer(text):
            target = nfc(m.group(1))
            if not target:
                continue
            if target in by_key:
                hit = by_key[target]
            elif target in by_base:
                hit = sorted(by_base[target], key=len)[0]
            else:
                unresolved += 1
                continue
            if hit != key:
                adj[key].add(hit)
                adj[hit].add(key)
    return adj, unresolved


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--vault", required=True)
    ap.add_argument("--min", type=int, default=5, help="minimum common neighbours")
    ap.add_argument("--md", help="write the proposal table to this markdown file")
    a = ap.parse_args()

    notes = scan(a.vault)
    adj, unresolved = build(notes)
    edges = sum(len(v) for v in adj.values()) // 2
    tri = 0
    for u in adj:
        for v in adj[u]:
            if v > u:
                tri += len(adj[u] & adj[v])
    tri //= 3

    pairs = []
    keys = sorted(adj)
    for i, u in enumerate(keys):
        nu = adj[u]
        for v in keys[i + 1 :]:
            if v in nu:
                continue
            c = len(nu & adj[v])
            if c >= a.min:
                pairs.append((c, u, v))
    pairs.sort(key=lambda x: (-x[0], x[1], x[2]))

    print(f"{len(notes)} notes · {edges} arêtes · {tri} triangles · {unresolved} liens non résolus")
    print(f"{len(pairs)} paires avec ≥{a.min} voisins communs")
    for c, u, v in pairs[:15]:
        print(f"  {c:2d}  {u}  ⇄  {v}")

    if a.md:
        with open(a.md, "w", encoding="utf-8") as f:
            f.write("# Triangles ouverts — liens proposés par fermeture triadique\n\n")
            f.write(
                f"{len(notes)} notes, {edges} arêtes, {tri} triangles, {unresolved} liens non résolus. "
                f"Seuil : ≥ {a.min} voisins communs → {len(pairs)} paires.\n\n"
            )
            f.write("À relire à la main : chaque ligne est une paire NON reliée qui partage ces voisins.\n\n")
            for c, u, v in pairs:
                common = sorted(adj[u] & adj[v])[:5]
                f.write(f"- **{u}** ⇄ **{v}** — {c} voisins communs ({', '.join(common)})\n")
        print(f"→ {a.md}")


if __name__ == "__main__":
    sys.exit(main())

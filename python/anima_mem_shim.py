"""Shim `mem` → `anima` (CLI Rust) : même API minimale que mem.py pour le plugin anima-memory.

Le plugin charge `mem_script` par configuration : pour basculer, pointer `mem_script` sur ce
fichier (ou copier ce fichier à la place). Zéro LLM, zéro réseau : tout passe par le binaire
`anima` (ANIMA_BIN, sinon target/release puis target/debug du dépôt).

Couvert aujourd'hui : wake, brief, verifier, source, absence, echeance, find, resume, touch,
next, decide, fait, hot, tiers, find_topic (minimal), record_recall (no-op).
Non couvert encore : load_all() (structure riche de memory_logic), _facts_mod() — voir
docs/PARITE_PLUGIN.md.
"""
from __future__ import annotations

import os
import subprocess
from pathlib import Path

_VAULT = os.environ.get("ANIMA_VAULT", "/Volumes/Stockage/Obsidian/vault/Hermes/Memory")
_BIN = None


def _bin() -> str:
    global _BIN
    if _BIN:
        return _BIN
    cand = os.environ.get("ANIMA_BIN", "")
    if cand and Path(cand).exists():
        _BIN = cand
        return _BIN
    repo = Path(__file__).resolve().parents[1]
    for sub in ("release", "debug"):
        p = repo / "target" / sub / "anima"
        if p.exists():
            _BIN = str(p)
            return _BIN
    raise FileNotFoundError("binaire anima introuvable (ANIMA_BIN ?)")


def _run(*args: str, timeout: int = 30) -> str:
    env = dict(os.environ)
    env.setdefault("ANIMA_VAULT", _VAULT)
    p = subprocess.run([_bin(), *args], capture_output=True, text=True, timeout=timeout, env=env)
    if p.returncode != 0:
        return (p.stderr or p.stdout or "").strip()
    return p.stdout.rstrip("\n")


def _anima_json(*args):
    import json as _json
    try:
        return _json.loads(_run(*args) or "[]")
    except Exception:
        return []


def _vault() -> str:
    return os.environ.get("ANIMA_VAULT", _VAULT)


def cmd_wake(budget: float = 500) -> str:
    return _run("wake", "--budget", str(int(budget)), "--vault", _vault())


def cmd_brief(budget: int = 1400) -> str:
    return _run("brief", "--budget", str(int(budget)), "--vault", _vault())


def cmd_verifier(question: str, sujet: str = "", budget: int = 900) -> str:
    return _run("verifier", question, "--sujet", sujet or "", "--vault", _vault())


def cmd_source(arg: str, needle: str = "", db: str = "") -> str:
    args = ["source", arg, "--vault", _vault()]
    if needle:
        args += ["--needle", needle]
    if db:
        args += ["--db", db]
    return _run(*args)


def cmd_absence(sujet: str, question: str) -> str:
    if not sujet:
        return "absence : sujet requis"
    return _run("sujet", "absence", sujet, question, "--vault", _vault())


def cmd_echeance(sujet: str, date: str) -> str:
    return _run("sujet", "echeance", sujet, date or "-", "--vault", _vault())


def cmd_find(q: str) -> str:
    return _run("search", q)


def cmd_resume(q: str) -> str:
    return _run("resume", q, "--vault", _vault())


def cmd_touch(q: str, note: str, ref: str = "", deduit: bool = False) -> str:
    args = ["sujet", "touch", q, note, "--vault", _vault()]
    if ref:
        args += ["--ref", ref]
    if deduit:
        args.append("--deduit")
    return _run(*args)


def cmd_next(q: str, action: str) -> str:
    return _run("sujet", "next", q, action, "--vault", _vault())


def cmd_decide(q: str, text: str) -> str:
    return _run("fait", "new", q, text, "--type", "decision")


def cmd_fait(slug: str, text: str, source: str = "", remplace: str = "") -> str:
    args = ["fait", "new", slug, text]
    if source:
        args += ["--source", source]
    if remplace:
        args += ["--remplace", remplace]
    return _run(*args)


def cmd_hot(days: float = 3.0) -> str:
    return _run("hot", "--vault", _vault())


def cmd_tiers() -> str:
    return _run("tiers", "--vault", _vault())


def find_topic(q: str):
    out = _run("sujets", str(Path(_vault()) / "2-Chantiers"))
    ql = (q or "").strip().lower()
    for l in out.splitlines():
        if l.startswith("—") or " · " not in l:
            continue
        topic, rest = l.split(" · ", 1)
        if topic.lower() == ql or ql in topic.lower() or ql in rest.lower():
            return {"slug": topic.strip(), "title": rest.split(" · ")[0].strip(), "status": "", "prochain_pas": ""}
    return None


def load_all():
    """Sujets au format attendu par memory_logic (JSON de `anima sujets --json`)."""
    rows = _anima_json("sujets", str(Path(_vault()) / "2-Chantiers"), "--json")
    for r in rows:
        r.setdefault("addr", r.get("slug", ""))
        r.setdefault("meta", {})
    return rows


topics = load_all


def record_recall(slug: str) -> None:
    return None


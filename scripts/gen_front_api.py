#!/usr/bin/env python3
"""Génère l'index du branchement front ↔ reste : docs/FRONT_API.md + docs/front-api.json.

Sources lues dans le dépôt (aucune réseau, aucun modèle) :
  apps/studio/src-tauri/src/main.rs     commandes Tauri (#[tauri::command])
  apps/studio/ui/index.html             ce que le front appelle (invoke / action)
  apps/studio/ui/snapshot-exemple.json  la forme du snapshot
  crates/anima-core/src/journal.rs      les types d'événements (KINDS)
  crates/anima-core/src/*.rs            l'API publique du cœur (pub fn / struct / enum / const)
  crates/anima-cli/src/main.rs          l'aide CLI (lignes « anima … ») et les outils MCP
  sdk/python, sdk/typescript            les clients

Usage : python3 scripts/gen_front_api.py
"""
from __future__ import annotations

import json
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parent.parent
TAURI = ROOT / "apps/studio/src-tauri/src/main.rs"
UI = ROOT / "apps/studio/ui/index.html"
SNAP = ROOT / "apps/studio/ui/snapshot-exemple.json"
CORE = ROOT / "crates/anima-core/src"
CLI = ROOT / "crates/anima-cli/src/main.rs"

SNAPSHOT_DOC = {
    "version": "anima-core version string",
    "today": "today's date, AAAA-MM-JJ",
    "home": "ANIMA home path (~/.anima)",
    "vault": "topic vault path (ANIMA_VAULT, 2-Chantiers)",
    "wake": "{text, tokens, refs} — the wake packet the agent receives",
    "faits": "Facts[] — the journal replayed (statut, preuve, type, espace, tags, valide_du…)",
    "sujets": "Sujet[] — vault topics (topic, title, status, cible, prochain_pas, echeance…)",
    "acteurs": "Acteur[] — registry (ref, nom, role, autorite, espaces, actif…)",
    "liens": "Lien[] — typed relations between facts (relation, de, vers…)",
    "entites": "Entite[] — entities derived from the living facts (cle, noms, faits, sujets)",
    "evenements": "Event[] — the raw hash-chained journal",
    "lint": "list of lint findings (facts::lint)",
    "gen_ms": "snapshot build time, ms",
    "journal_ok": "true when the hash chain verifies",
    "journal_msg": "« N événement(s), chaîne valide » or the error",
    "sante": "{indice, vives, supplantees, ecartees, dormantes, sujets, chaines, faits, orphelins…}",
    "calendrier": "[{date, j, faits, occurrences, sujets}] — touched days",
    "ordonnances": "Ordonnance[] — the doctor's prescriptions (id, genre, constat, soin, applicable)",
    "prefs": "{lang, wake_budget}",
    "mcp": "{configured, clients[], binary}",
}


def ligne_de(texte: str, pos: int) -> int:
    return texte.count("\n", 0, pos) + 1


def tauri_commands() -> list[dict]:
    src = TAURI.read_text()
    ui = UI.read_text()
    out = []
    pat = re.compile(r"#\[tauri::command\]\s*\n(?:\s*///[^\n]*\n)*\s*fn\s+(\w+)\s*\(([^)]*)\)\s*->\s*([^{\n]+)\{")
    for m in pat.finditer(src):
        nom, params, ret = m.group(1), " ".join(m.group(2).split()), m.group(3).strip()
        appels = len(re.findall(r'(?:invoke|action)\(\s*"%s"' % re.escape(nom), ui))
        doc = ""
        avant = src[: m.start()].rstrip("\n").split("\n")
        bloc = []
        for l in reversed(avant):
            t = l.strip()
            if t.startswith("///"):
                bloc.append(t[3:].strip())
            elif t == "":
                continue
            else:
                break
        doc = " ".join(reversed(bloc))
        out.append(
            {
                "nom": nom,
                "params": params,
                "retour": ret,
                "ligne": ligne_de(src, m.start()),
                "doc": doc,
                "appelee_par_le_front": appels > 0,
            }
        )
    return out


def shape(v, profondeur: int = 0):
    """Type JSON lisible, listes tronquées à un élément."""
    if isinstance(v, dict):
        if profondeur >= 2:
            return "{…}"
        return {k: shape(x, profondeur + 1) for k, x in v.items()}
    if isinstance(v, list):
        return [shape(v[0], profondeur + 1)] if v else []
    if v is None:
        return "null"
    return type(v).__name__


def snapshot() -> dict:
    if not SNAP.exists():
        return {}
    d = json.loads(SNAP.read_text())
    return {"cles": {k: {"type": shape(v), "doc": SNAPSHOT_DOC.get(k, "")} for k, v in d.items()}}


def evenements() -> list[str]:
    src = (CORE / "journal.rs").read_text()
    m = re.search(r"pub const KINDS: &\[&str\] = &\[(.*?)\];", src, re.S)
    return re.findall(r'"([a-z_]+)"', m.group(1)) if m else []


def core_api() -> dict:
    out = {}
    for f in sorted(CORE.glob("*.rs")):
        lignes = f.read_text().split("\n")
        items = []
        for i, l in enumerate(lignes, 1):
            m = re.match(r"pub (fn|struct|enum|const) (\w+)(.*)", l)
            if not m:
                continue
            genre, nom, reste = m.group(1), m.group(2), m.group(3)
            if genre == "fn":
                reste = reste.rstrip("{").rstrip()
                sig = f"{nom}{reste.split('{')[0].strip()}"
                items.append({"genre": "fn", "nom": nom, "sig": sig[:200], "ligne": i})
            else:
                items.append({"genre": genre, "nom": nom, "ligne": i})
        if items:
            out[f.stem] = items
    return out


def cli_aide() -> list[str]:
    src = CLI.read_text()
    m = re.search(r"fn usage\(\)\s*\{(.*?)\n\}", src, re.S)
    if not m:
        return []
    return [x.strip() for x in re.findall(r'println!\("  (anima [^"]*)"\);', m.group(1))]


def mcp_tools() -> list[dict]:
    src = CLI.read_text()
    out = []
    for m in re.finditer(r'json!\(\{"name": "(anima_\w+)", "description": "((?:[^"\\]|\\.)*)"', src):
        out.append({"nom": m.group(1), "description": m.group(2)[:160]})
    return out


def sdk() -> dict:
    out = {}
    py = ROOT / "sdk/python/anima_studio/__init__.py"
    if py.exists():
        t = py.read_text()
        out["python"] = [
            f"class {m.group(1)}" for m in re.finditer(r"^class (\w+)", t, re.M)
        ] + [
            "  " + m.group(1)
            for m in re.finditer(r"^    def (\w+)\(", t, re.M)
            if not m.group(1).startswith("_")
        ]
    ts = ROOT / "sdk/typescript/index.js"
    if ts.exists():
        t = ts.read_text()
        out["typescript"] = [
            f"class {m.group(1)}" for m in re.finditer(r"^class (\w+)", t, re.M)
        ] + [
            "  " + m.group(1)
            for m in re.finditer(r"^  (\w+)\(", t, re.M)
            if not m.group(1).startswith("_")
        ]
    return out


def md(data: dict) -> str:
    p = []
    p.append("# Front ↔ the rest — the wiring index\n")
    p.append("Generated by `scripts/gen_front_api.py` — **do not edit by hand**, re-run the script.\n")
    p.append("Machine-readable twin: [`front-api.json`](front-api.json). The UI guide is\n"
             "[`apps/studio/ui/GUIDE.md`](../apps/studio/ui/GUIDE.md).\n")

    p.append("## 1. Tauri commands (`apps/studio/src-tauri/src/main.rs`)\n")
    p.append("| command | params | returns | line | called by the UI | doc |")
    p.append("|---|---|---|---:|---|---|")
    for c in data["tauri"]:
        p.append(
            f"| `{c['nom']}` | `{c['params'] or '—'}` | `{c['retour']}` | {c['ligne']} | "
            f"{'yes' if c['appelee_par_le_front'] else '**no**'} | {c['doc'] or ''} |"
        )
    p.append("\nThe UI calls them through `action(cmd, args)` → `window.__TAURI__.core.invoke(cmd, args)`;\n"
             "in the browser preview (`file://`) there is no Tauri, the UI reads `snapshot.json` instead.\n"
             "A write command returns `{ok, message, snapshot?}` — the UI replaces `SNAP` and redraws.\n")

    p.append("## 2. Snapshot (`anima-studio --dump`, or the `snapshot` command)\n")
    for k, v in data["snapshot"].get("cles", {}).items():
        p.append(f"- **`{k}`** — {v['doc']}\n")
    p.append("\nType shapes (truncated) live in `front-api.json` → `snapshot.cles.<key>.type`.\n")

    p.append("## 3. Journal event kinds (`crates/anima-core/src/journal.rs` → `KINDS`)\n")
    p.append(", ".join(f"`{k}`" for k in data["evenements"]) + "\n")

    p.append("## 4. Core API by module (`crates/anima-core/src/`) — the public surface\n")
    p.append("Signature and line. Everything else is private; the front should not reach further.\n")
    for mod, items in data["core"].items():
        p.append(f"### `{mod}`\n")
        for it in items:
            if it["genre"] == "fn":
                p.append(f"- `{it['sig']}` — l.{it['ligne']}")
            else:
                p.append(f"- **{it['genre']}** `{it['nom']}` — l.{it['ligne']}")
        p.append("")

    p.append("## 5. CLI (`anima …`)\n")
    p.append("```")
    p.extend(data["cli"])
    p.append("```\n")

    p.append("## 6. MCP tools (`anima mcp`)\n")
    for t in data["mcp"]:
        p.append(f"- **`{t['nom']}`** — {t['description']}")
    p.append("")

    p.append("## 7. SDK\n")
    for lang, noms in data["sdk"].items():
        p.append(f"**{lang}**\n")
        p.append("```")
        p.extend(noms)
        p.append("```\n")
    return "\n".join(p) + "\n"


def main() -> None:
    data = {
        "tauri": tauri_commands(),
        "snapshot": snapshot(),
        "evenements": evenements(),
        "core": core_api(),
        "cli": cli_aide(),
        "mcp": mcp_tools(),
        "sdk": sdk(),
    }
    (ROOT / "docs/front-api.json").write_text(json.dumps(data, ensure_ascii=False, indent=1))
    (ROOT / "docs/FRONT_API.md").write_text(md(data))
    print(
        f"FRONT_API : {len(data['tauri'])} commandes Tauri, {len(data['evenements'])} types d'événement, "
        f"{sum(len(v) for v in data['core'].values())} items publics, {len(data['cli'])} lignes CLI, "
        f"{len(data['mcp'])} outils MCP"
    )


if __name__ == "__main__":
    main()

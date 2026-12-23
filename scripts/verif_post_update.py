#!/usr/bin/env python3
"""Vérification post-mise-à-jour d'Hermès : la chaîne ANIMA reste-t-elle en ordre ?

Contrôle, dans l'ordre : version d'Hermès, plugin (fichier, version, config),
binaire anima, journal (chaîne de hachage), wake, façade plugin, et un essai réel
des hooks du plugin avec un faux ctx (réveil + mini-paquet).
Usage : python3 scripts/verif_post_update.py [--json]
"""
import hashlib
import importlib.util
import json
import os
import pathlib
import re
import subprocess
import sys
import tempfile

HOME = pathlib.Path.home()
ANIMA = HOME / "Projects/anima-studio/target/release/anima"
PROFILE = HOME / ".hermes/profiles/anima-test"
PLUGIN = PROFILE / "plugins/anima-memory/__init__.py"
PLUGIN_YAML = PROFILE / "plugins/anima-memory/plugin.yaml"
CFG = PROFILE / "config.yaml"
VAULT = pathlib.Path("/Volumes/Stockage/Obsidian/vault/Hermes/Memory")
ANIMA_HOME = HOME / ".anima"

res = []


def rec(nom, ok, detail=""):
    res.append({"nom": nom, "ok": bool(ok), "detail": str(detail)[:300]})
    print(("PASS " if ok else "FAIL ") + nom + (" — " + str(detail)[:200] if detail else ""))


def run(cmd, timeout=60, env=None):
    try:
        p = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout, env=env)
        return p.returncode, (p.stdout or "") + (p.stderr or "")
    except Exception as e:  # noqa: BLE001
        return 99, f"EXC {e}"


def main():
    # 1. version d'Hermès
    rc, out = run(["hermes", "--version"])
    rec("hermes --version", rc == 0 and "Hermes Agent" in out, out.strip().splitlines()[0] if out.strip() else "")

    # 2. plugin : fichier, version, api
    try:
        h = hashlib.sha256(PLUGIN.read_bytes()).hexdigest()[:16]
        rec("plugin __init__.py", True, f"{PLUGIN.stat().st_size} o sha256:{h}")
    except Exception as e:  # noqa: BLE001
        rec("plugin __init__.py", False, e)
    try:
        y = PLUGIN_YAML.read_text()
        ver = re.search(r'^version:\s*"([^"]+)"', y, re.M)
        api = re.search(r"^api_version:\s*(\d+)", y, re.M)
        req = re.search(r'^requires_hermes:\s*"([^"]+)"', y, re.M)
        rec("plugin.yaml", bool(ver and api), f"version {ver.group(1) if ver else '?'} · api {api.group(1) if api else '?'} · requires {req.group(1) if req else '?'}")
    except Exception as e:  # noqa: BLE001
        rec("plugin.yaml", False, e)

    # 3. config du profil : réglages du plugin
    try:
        c = CFG.read_text()
        ok = all(s in c for s in ("anima-memory:", "capture_faits: true", "wake_budget_tokens: 1000", "anima_mem_shim.py"))
        rec("config.yaml (réglages anima-memory)", ok, "capture_faits / wake_budget / mem_script présents" if ok else "un réglage manque")
    except Exception as e:  # noqa: BLE001
        rec("config.yaml", False, e)

    # 4. plugin vu par Hermès comme activé
    rc, out = run(["hermes", "-p", "anima-test", "plugins", "list"], timeout=90)
    lignes = [l for l in out.splitlines() if "anima-memory" in l]
    ok = any("enabled" in l and "user" in l for l in lignes)
    rec("hermes plugins list → anima-memory enabled (user)", ok, lignes[-1].strip()[:160] if lignes else "absent")

    # 5. binaire anima
    rc, out = run([str(ANIMA), "--version"])
    rec("binaire anima", rc == 0, out.strip()[:120])

    # 6. journal (chaîne de hachage)
    rc, out = run([str(ANIMA), "journal", "verify"])
    rec("journal verify", rc == 0 and "chaîne valide" in out, out.strip().splitlines()[-1][:160] if out.strip() else "")

    # 7. wake
    rc, out = run([str(ANIMA), "wake", "--palier", "M", "--vault", str(VAULT)])
    ok = rc == 0 and "IDENTITÉ" in out and "LE LEVIER" in out and len(out) > 300
    rec("anima wake --palier M", ok, f"{len(out)} car. ≈ {len(out)//4} t")

    # 8. façade plugin (CLI)
    rc, out = run([str(ANIMA), "plugin", "match", "anima memoire wake ancres", "--seuil", "0.0", "--vault", str(VAULT)])
    ok = rc == 0 and out.strip().startswith("[")
    rec("anima plugin match", ok, out.strip()[:120])

    # 9. hooks du plugin (SDK hermes_sdk) — TestHost hors ligne : réveil + mini-paquet + outil
    try:
        import sys as _sys
        _sys.path.insert(0, str(HOME / ".hermes/hermes-agent"))
        spec = importlib.util.spec_from_file_location("anima_plugin_verif", str(PLUGIN))
        m = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(m)
        tmp = pathlib.Path(tempfile.mkdtemp(prefix="anima-verif-"))
        m._STATE_FILE = tmp / "state.json"
        m._INJECT_LOG = tmp / "inject.log"
        from hermes_sdk.testing import FakeServices, TestHost
        subs = [sub.hook.name for sub in getattr(m.plugin, "subscriptions", ())]
        tools = [t.name for t in getattr(m.plugin, "tools", ())]
        hooks_ok = all(h in subs for h in ("pre_llm_call", "post_llm_call", "post_compaction", "on_session_end")) and "anima_mem" in tools
        rec("plugin SDK : 4 hooks + tool", hooks_ok, ",".join(sorted(set(subs))) + " | " + ",".join(tools))
        settings = {"mem_script": str(HOME / "Projects/anima-studio/python/anima_mem_shim.py"),
                    "wake_budget_tokens": 1000}
        import uuid
        sid_v = "verif-" + uuid.uuid4().hex[:8]
        with TestHost(m.plugin, services=FakeServices(settings=settings)) as host:
            r1 = host.fire_hook("pre_llm_call", {"session_id": sid_v, "user_message": "bonjour",
                                                 "conversation_history": [], "is_first_turn": True,
                                                 "platform": "desktop"}) or []
            c1 = (r1[0] or {}).get("context", "") if r1 and isinstance(r1[0], dict) else ""
            rec("hook pre_llm_call 1er tour → réveil", "MÉMOIRE VIVANTE" in c1 and "ANCRES" in c1, f"{len(c1)} car.")
            r2 = host.fire_hook("pre_llm_call", {"session_id": sid_v,
                                                 "user_message": "On parle du wake et des ancres, comment ça marche ?",
                                                 "conversation_history": [], "is_first_turn": False,
                                                 "platform": "desktop"}) or []
            c2 = (r2[0] or {}).get("context", "") if r2 and isinstance(r2[0], dict) else ""
            rec("hook pre_llm_call tour 2 → mini-paquet", "MÉMOIRE" in c2 and "anima-" in c2, f"{len(c2)} car.")
            t = host.call_tool("anima_mem", {"action": "tiers"})
            rec("outil anima_mem (TestHost SDK)", '"ok": true' in str(t), str(t)[:90])
    except Exception as e:  # noqa: BLE001
        rec("essai des hooks du plugin", False, f"EXC {e}")

    # 10. journal du gateway : erreurs de plugin récentes
    log = HOME / ".hermes/logs/gateway.log"
    try:
        lines = log.read_text(errors="ignore").splitlines()[-400:]
        bad = [l for l in lines if "anima-memory" in l and re.search(r"error|traceback|exception|failed", l, re.I)]
        rec("gateway.log : pas d'erreur anima-memory (400 dernières lignes)", not bad, bad[-1][:200] if bad else "")
    except Exception as e:  # noqa: BLE001
        rec("gateway.log", False, e)

    n_ok = sum(1 for r in res if r["ok"])
    print(f"\n=== {n_ok}/{len(res)} contrôles OK ===")
    if "--json" in sys.argv:
        print(json.dumps(res, ensure_ascii=False))
    return 0 if n_ok == len(res) else 1


if __name__ == "__main__":
    sys.exit(main())

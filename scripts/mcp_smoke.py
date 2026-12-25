#!/usr/bin/env python3
"""MCP smoke test: talk to `anima mcp` the way Claude Code / Cursor do.

Newline-delimited JSON-RPC 2.0 over stdio:
  initialize → notifications/initialized → tools/list → tools/call → unknown tool.

Usage:
  python3 scripts/mcp_smoke.py [--bin ./target/release/anima] [--home DIR]
                               [--vault DIR] [--allow-write]

Exit code 0 if every check passes, 1 otherwise.
"""
import argparse
import json
import os
import subprocess
import sys


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--bin", default="./target/release/anima")
    ap.add_argument("--home", default=None)
    ap.add_argument("--vault", default=None)
    ap.add_argument("--allow-write", action="store_true")
    a = ap.parse_args()

    env = dict(os.environ)
    if a.home:
        env["ANIMA_HOME"] = a.home
    args = [a.bin, "mcp"]
    if a.vault:
        args += ["--vault", a.vault]
    if a.allow_write:
        args += ["--allow-write"]

    proc = subprocess.Popen(args, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                            stderr=subprocess.PIPE, text=True, env=env)

    def send(msg: dict) -> None:
        proc.stdin.write(json.dumps(msg) + "\n")
        proc.stdin.flush()

    def recv() -> dict:
        line = proc.stdout.readline()
        if not line:
            raise RuntimeError("server closed the stream: " + proc.stderr.read()[:400])
        return json.loads(line)

    checks = []

    def check(name: str, ok: bool, detail: str = "") -> None:
        checks.append(ok)
        print(("PASS " if ok else "FAIL ") + name + ((" — " + detail) if detail else ""))

    try:
        send({"jsonrpc": "2.0", "id": 1, "method": "initialize",
              "params": {"protocolVersion": "2025-06-18", "capabilities": {},
                         "clientInfo": {"name": "anima-smoke", "version": "1.0"}}})
        r = recv()
        info = r.get("result", {}).get("serverInfo", {})
        check("initialize", info.get("name") == "anima-studio", str(info))
        check("capabilities.tools", "tools" in r.get("result", {}).get("capabilities", {}))

        send({"jsonrpc": "2.0", "method": "notifications/initialized"})
        send({"jsonrpc": "2.0", "id": 2, "method": "tools/list"})
        tools = [t["name"] for t in recv()["result"]["tools"]]
        base = {"anima_wake", "anima_dossier", "anima_search", "anima_why"}
        check("tools/list", base <= set(tools), ",".join(tools))
        check("anima_fact gated", ("anima_fact" in tools) == a.allow_write)

        def call(i: int, name: str, arguments: dict) -> dict:
            send({"jsonrpc": "2.0", "id": i, "method": "tools/call",
                  "params": {"name": name, "arguments": arguments}})
            return recv()["result"]

        res = call(3, "anima_wake", {})
        txt = res["content"][0]["text"]
        check("anima_wake", res.get("isError") is False and len(txt) > 50, f"{len(txt)} chars")

        res = call(4, "anima_dossier", {})
        check("anima_dossier", res.get("isError") is False)

        res = call(5, "anima_search", {"query": "cockpit port", "limit": 5})
        check("anima_search", res.get("isError") is False, res["content"][0]["text"].splitlines()[0][:90] if res["content"][0]["text"].strip() else "")

        res = call(6, "anima_why", {"ref": "F-ZZZZ9999"})
        check("anima_why unknown ref is an error", res.get("isError") is True)

        res = call(7, "nope", {})
        check("unknown tool is an error", res.get("isError") is True)
    except Exception as e:  # noqa: BLE001
        print("FAIL exception —", e)
        checks.append(False)
    finally:
        try:
            proc.stdin.close()
            proc.wait(timeout=5)
        except Exception:  # noqa: BLE001
            proc.kill()

    print(f"{sum(checks)}/{len(checks)} checks passed")
    return 0 if all(checks) else 1


if __name__ == "__main__":
    sys.exit(main())

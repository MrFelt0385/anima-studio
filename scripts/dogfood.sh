#!/bin/sh
# ANIMA Studio — dogfood: one full session against a throw-away home.
# Exercises: write a fact, supersede it, reopen the chain, search, wake, export, MCP smoke.
set -eu

BIN="${ANIMA_BIN:-./target/release/anima}"
H="$(mktemp -d)"
export ANIMA_HOME="$H"
trap 'rm -rf "$H"' EXIT

echo "== home: $H"
echo "== 1. two facts, the second supersedes the first"
"$BIN" fait new demo "Le cockpit tourne sur le port 3001" --source s:dogfood
"$BIN" fait new demo "Le cockpit tourne sur le port 3002" --source s:dogfood --remplace "$("$BIN" export --format json | python3 -c 'import json,sys; print(json.load(sys.stdin)[0]["id"])')"

"$BIN" index rebuild >/dev/null
echo "== 2. search"
"$BIN" search "cockpit port"

echo "== 3. why (the chain, oldest -> newest)"
"$BIN" why "cockpit port" || true

echo "== 4. dossier (living facts)"
"$BIN" dossier

echo "== 5. wake"
"$BIN" wake | head -20

echo "== 6. export"
"$BIN" export --format json | python3 -c 'import json,sys; print(len(json.load(sys.stdin)), "facts")'

echo "== 7. MCP smoke"
python3 scripts/mcp_smoke.py --bin "$BIN" --home "$H"

echo "== dogfood OK"

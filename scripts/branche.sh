#!/bin/sh
# Prepare a short-lived topic branch from an up-to-date main.
# Usage: sh scripts/branche.sh <type/subject>   e.g. feat/chrono-type-filter
set -eu

name="${1:-}"
if [ -z "$name" ]; then
  echo "usage: sh scripts/branche.sh <type/subject>   (feat/…, fix/…, docs/…, chore/…)" >&2
  exit 2
fi

if [ -n "$(git status --porcelain)" ]; then
  echo "Working copy is not clean: commit or stash your changes before switching branches." >&2
  exit 1
fi

git fetch --quiet origin
if ! git switch main >/dev/null 2>&1; then
  git checkout main >/dev/null
fi
git pull --ff-only --quiet

if git show-ref --verify --quiet "refs/heads/$name"; then
  git switch "$name" >/dev/null
  echo "Branch $name already exists — switched to it."
else
  git switch -c "$name" >/dev/null
  echo "Branch $name created from main ($(git rev-parse --short HEAD))."
fi

#!/usr/bin/env python3
"""Append the GitHub visibility counters of anima-studio to a local JSONL history.

GitHub's traffic API only keeps a 14-day window, so a weekly cron run builds the
history over time: date, views/clones (total and unique), stars, forks, watchers.

Usage: github_traffic.py [--repo OWNER/NAME] [--out FILE]
Counters are read through `gh api` (GitHub CLI logged in, push access on the repo).
"""
import argparse
import datetime
import json
import os
import subprocess

REPO = "MrFelt0385/anima-studio"
OUT = "~/Projects/memoire-anima/anima-studio-traffic.jsonl"


def gh(path: str) -> dict:
    r = subprocess.run(["gh", "api", path], capture_output=True, text=True, timeout=60)
    if r.returncode != 0:
        raise RuntimeError(r.stderr.strip()[:200])
    return json.loads(r.stdout)


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--repo", default=REPO)
    ap.add_argument("--out", default=OUT)
    a = ap.parse_args()

    views = gh(f"repos/{a.repo}/traffic/views")
    clones = gh(f"repos/{a.repo}/traffic/clones")
    info = gh(f"repos/{a.repo}")
    row = {
        "date": datetime.date.today().isoformat(),
        "views": views.get("count", 0),
        "views_uniques": views.get("uniques", 0),
        "clones": clones.get("count", 0),
        "clones_uniques": clones.get("uniques", 0),
        "stars": info.get("stargazers_count", 0),
        "forks": info.get("forks_count", 0),
        "watchers": info.get("subscribers_count", 0),
    }
    out = os.path.expanduser(a.out)
    os.makedirs(os.path.dirname(out), exist_ok=True)
    with open(out, "a", encoding="utf-8") as f:
        f.write(json.dumps(row, ensure_ascii=False) + "\n")
    print(
        f"github traffic {row['date']} (14-day window): {row['views']} views "
        f"({row['views_uniques']} unique), {row['clones']} clones "
        f"({row['clones_uniques']} unique), {row['stars']} stars, "
        f"{row['forks']} forks, {row['watchers']} watchers"
    )


if __name__ == "__main__":
    main()

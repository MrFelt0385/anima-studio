#!/usr/bin/env python3
"""Re-juge les lignes dont la réponse du juge est vide (budget de tokens mangé par le raisonnement)."""
import json, sys
from pathlib import Path
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
D = json.load(open(HERE / "longmemeval_s_cleaned.json"))
import juge_prompt as JP


def parse(t):
    s = (t or "").strip().lower()
    if s in ("y", "yes", "yes.", "y."):
        return 1
    if "yes" in s and "no" not in s:
        return 1
    return 0


NAMES = {
    "bench_v57_full.juge_claude-sonnet-5.6.jsonl": "anthropic/claude-sonnet-5.6",
    "bench_v57_full.juge_gemini-4-neon.jsonl": "google/gemini-4-neon",
    "bench_v57_full.juge_deepseek-v4-pro.jsonl": "deepseek/deepseek-v4-pro",
    "bench_v57_full.juge_deepseek-v4-flash-0731.jsonl": "deepseek/deepseek-v4-flash-0731",
}

import importlib
for fname, model in NAMES.items():
    p = HERE / fname
    rows = [json.loads(l) for l in open(p)]
    vides = [i for i, r in enumerate(rows) if not str(r.get("brut", "")).strip()]
    if not vides:
        continue
    sys.argv = ["juge_tiers.py", model]
    if "JT" in globals():
        importlib.reload(sys.modules["juge_tiers"])
    import juge_tiers as JT
    fixed = 0
    for i in vides:
        r = rows[i]; q = D[int(r["qi"])]
        pr = JP.prompt_for(q["question_type"], q["question"], str(q.get("answer") or ""), r["ans"])
        out = JT.ask(model, pr, mt=600)
        if out.strip():
            r["brut"] = out[:120]; r["j_tiers"] = parse(out); fixed += 1
    with open(p, "w") as f:
        for r in rows:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")
    ok = sum(int(r["j_tiers"]) for r in rows)
    print(f"{fname}: {len(vides)} vides → {fixed} réparés | score {ok}/{len(rows)} = {ok/len(rows):.3f}")

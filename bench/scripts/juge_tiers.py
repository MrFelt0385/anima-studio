#!/usr/bin/env python3
"""Juge tiers (V2.3) — re-note les 500 réponses de bench_v57_full.jsonl avec un autre juge
que le lecteur (deepseek-v4.1-flash). Aucun appel au lecteur, seulement le juge.

Usage : python3 juge_tiers.py <model> [limit]
Écrit bench_v57_full.juge_<slug>.jsonl
"""
import json, ssl, sys, threading, urllib.request
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import juge_prompt as JP

AUTH = json.loads((Path.home() / ".hermes/auth.json").read_text())
_N = AUTH["providers"]["nous"]
KEY = _N.get("agent_key") or _N.get("access_token")
BASE = (_N.get("inference_base_url") or "https://inference-api.nousresearch.com/v1").rstrip("/")
CTX = ssl.create_default_context(); CTX.check_hostname = False; CTX.verify_mode = ssl.CERT_NONE

MODEL = sys.argv[1] if len(sys.argv) > 1 else "anthropic/claude-sonnet-5.6"
LIMIT = int(sys.argv[2]) if len(sys.argv) > 2 else 500
MT = int(sys.argv[3]) if len(sys.argv) > 3 else 80
SLUG = MODEL.split("/")[-1].replace(":", "_")

_lock = threading.Lock()
USAGE = {"prompt": 0, "completion": 0, "cost": 0.0, "calls": 0}


def ask(model, prompt, mt=None):
    mt = mt or MT
    payload = {"model": model, "temperature": 0, "max_tokens": mt,
               "reasoning": {"effort": "low"},
               "messages": [{"role": "user", "content": prompt}]}
    req = urllib.request.Request(BASE + "/chat/completions", data=json.dumps(payload).encode(),
                                 headers={"Content-Type": "application/json", "Authorization": "Bearer " + KEY})
    for a in (1, 2):
        try:
            r = json.load(urllib.request.urlopen(req, timeout=180, context=CTX))
            u = r.get("usage") or {}
            with _lock:
                USAGE["prompt"] += u.get("prompt_tokens", 0)
                USAGE["completion"] += u.get("completion_tokens", 0)
                USAGE["cost"] += u.get("cost", 0) or 0.0
                USAGE["calls"] += 1
            c = (r["choices"][0]["message"].get("content") or "").strip()
            if not c:
                payload.pop("reasoning", None)
                req2 = urllib.request.Request(BASE + "/chat/completions", data=json.dumps(payload).encode(),
                    headers={"Content-Type": "application/json", "Authorization": "Bearer " + KEY})
                r2 = json.load(urllib.request.urlopen(req2, timeout=180, context=CTX))
                c = (r2["choices"][0]["message"].get("content") or "").strip()
            return c
        except Exception as e:
            if a == 2:
                return "ERR " + str(e)[:120]


D = json.load(open(HERE / "longmemeval_s_cleaned.json"))
import os
IN = os.environ.get("INPUT", "bench_v57_full.jsonl")
rows = [json.loads(l) for l in open(HERE / IN)][:LIMIT]


def one(row):
    q = D[int(row["qi"])]
    prompt = JP.prompt_for(q["question_type"], q["question"], str(q.get("answer") or ""), row["ans"])
    out = ask(MODEL, prompt)
    ok = 1 if ("yes" in out.lower() and "no" not in out.lower()) else 0
    return {"qi": row["qi"], "type": row["type"], "j_lecteur": row["j"], "j_tiers": ok,
            "brut": out[:120], "ans": row["ans"][:200], "gold": row["gold"][:200]}


with ThreadPoolExecutor(max_workers=8) as ex:
    res = list(ex.map(one, rows))

outf = HERE / (IN.replace(".jsonl", f".juge_{SLUG}.jsonl"))
with open(outf, "w") as f:
    for r in res:
        f.write(json.dumps(r, ensure_ascii=False) + "\n")

n = len(res)
ok_t = sum(r["j_tiers"] for r in res)
ok_l = sum(int(r["j_lecteur"]) for r in res)
print(f"{MODEL}: {ok_t}/{n} = {ok_t/n:.3f}  (juge lecteur: {ok_l}/{n} = {ok_l/n:.3f})")
by = {}
for r in res:
    by.setdefault(r["type"], [0, 0])
    by[r["type"]][0] += r["j_tiers"]; by[r["type"]][1] += 1
for k in sorted(by):
    print(f"  {k}: {by[k][0]}/{by[k][1]} = {by[k][0]/by[k][1]:.3f}")
print("usage:", USAGE)

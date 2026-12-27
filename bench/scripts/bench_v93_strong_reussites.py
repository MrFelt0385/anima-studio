#!/usr/bin/env python3
"""v92 — T7 (1/2) : strong-only. Le même contexte (core_ctx v82), le même protocole
(table + réponse), le même juge (deepseek) — mais lu par Claude Sonnet 5.6.
Échantillon stage-1 : 75 échecs v82 + 45 réussites (graine 0, comme vote_v86).
Écrit logs_core_v93_strong_ok.jsonl.
"""
import json, random, ssl, threading, urllib.request, importlib.util
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("v82", HERE / "bench_v82_core_obs.py")
v82 = importlib.util.module_from_spec(spec); spec.loader.exec_module(v82)
D, ask, m = v82.D, v82.ask, v82.m
v59 = v82.v59

AUTH = json.loads((Path.home() / ".hermes/auth.json").read_text())
_N = AUTH["providers"]["nous"]
KEY = _N.get("agent_key") or _N.get("access_token")
BASE = (_N.get("inference_base_url") or "https://inference-api.nousresearch.com/v1").rstrip("/")
TLS = ssl.create_default_context(); TLS.check_hostname = False; TLS.verify_mode = ssl.CERT_NONE
MODEL = "anthropic/claude-sonnet-5.6"
_lock = threading.Lock()
USAGE = {"prompt": 0, "completion": 0, "cost": 0.0, "calls": 0}


def ask_fort(system, user, mt):
    msgs = ([{"role": "system", "content": system}] if system else []) + [{"role": "user", "content": user}]
    payload = {"model": MODEL, "temperature": 0, "max_tokens": mt,
               "reasoning": {"effort": "low"}, "messages": msgs}
    req = urllib.request.Request(BASE + "/chat/completions", data=json.dumps(payload).encode(),
                                 headers={"Content-Type": "application/json", "Authorization": "Bearer " + KEY})
    for a in (1, 2):
        try:
            r = json.load(urllib.request.urlopen(req, timeout=300, context=TLS))
            u = r.get("usage") or {}
            with _lock:
                USAGE["prompt"] += u.get("prompt_tokens", 0)
                USAGE["completion"] += u.get("completion_tokens", 0)
                USAGE["cost"] += u.get("cost", 0) or 0.0
                USAGE["calls"] += 1
            c = (r["choices"][0]["message"].get("content") or "").strip()
            return c
        except Exception as e:
            if a == 2:
                return "ERR " + str(e)[:120]


V82 = {r["qi"]: r["j"] for r in (json.loads(l) for l in open(HERE / "logs_core_v82.jsonl"))}
fail = sorted(i for i, j in V82.items() if not j)
ok = sorted(i for i, j in V82.items() if j)


def run_one(qi):
    q = D[qi]
    ctx = v82.core_ctx(q, qi)
    tbl = ask_fort(v59.SYS_TABLE, f"CONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 500)
    ans = ask_fort(v59.SYS_ANSWER, f"EVIDENCE TABLE:\n{tbl}\n\nCONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 400)
    jp = m.JP.prompt_for(q["question_type"], q["question"], str(q.get("answer") or ""), ans)
    o = ask("", jp, 5)
    j = 1 if ("yes" in o.lower() and "no" not in o.lower()) else 0
    return {"qi": qi, "type": q["question_type"], "j_v82": V82[qi], "j": j,
            "ans": str(ans)[:300], "brut": str(o)[:80]}


if __name__ == "__main__":
    QIS = sorted(random.Random(1).sample(ok, 60))
    print(f"échantillon: 60 réussites v82 tirées au sort (graine 1)", flush=True)
    with ThreadPoolExecutor(max_workers=6) as ex:
        res = []
        for i, r in enumerate(ex.map(run_one, QIS), 1):
            res.append(r)
            if i % 10 == 0:
                print(f"{i}/{len(QIS)} — fort {sum(x['j'] for x in res)}/{len(res)} · v82 même échantillon {sum(x['j_v82'] for x in res)}/{len(res)}", flush=True)

    with open(HERE / "logs_core_v93_strong_ok.jsonl", "w") as f:
        for r in res:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")

    print(f"v93 STRONG sur réussites (Claude Sonnet 5.6) : {sum(x['j'] for x in res)}/{len(res)} = {sum(x['j'] for x in res)/len(res):.3f} | v82 même échantillon {sum(x['j_v82'] for x in res)}/{len(res)} = {sum(x['j_v82'] for x in res)/len(res):.3f}")
    by = {}
    for r in res:
        by.setdefault(r["type"], [0, 0, 0])
        by[r["type"]][0] += r["j"]; by[r["type"]][1] += 1; by[r["type"]][2] += r["j_v82"]
    for k in sorted(by):
        print(f"  {k:28s} fort {by[k][0]}/{by[k][1]} = {by[k][0]/by[k][1]:.3f} | v82 {by[k][2]}/{by[k][1]}")
    print("coût :", round(USAGE["cost"], 4), "$", USAGE)

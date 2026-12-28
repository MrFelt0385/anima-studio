#!/usr/bin/env python3
"""Stage 1 — Engram gate A/B (paid reader, 100 questions).

Question: does dropping the weak-support bullet lines from the context (the
"gate", stage 0: -21 % text, gold string lost in 4/500) change what the reader
answers? Same protocol as bench_v82_core_obs (table → answer → official judge),
same reader deepseek-v4.1-flash-1214, both arms on the SAME context string so
the pair is exact.

Arm "full": context from `anima contexte --large --today` (v82 path).
Arm "gate": same context, weak bullet lines removed (support <= 1 question word
in OBSERVATIONS / LIGNES RETENUES / REGISTRE DES DATES, session blocks kept).

Sample: 100 questions, stratified by type, seed 20261229.
Usage: python3 stage1_gate_ab.py [--n 100] [--workers 8] [--out bench/logs/stage1_gate_ab.jsonl]
"""
import argparse
import importlib.util
import json
import random
import ssl
import threading
import time
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent

spec = importlib.util.spec_from_file_location("s0", HERE / "stage0_gate_bullets.py")
s0 = importlib.util.module_from_spec(spec)
spec.loader.exec_module(s0)

_AUTH = json.loads((Path.home() / ".hermes/auth.json").read_text())
_NOUS = _AUTH["providers"]["nous"]
KEY = _NOUS.get("agent_key") or _NOUS.get("access_token")
BASE = (_NOUS.get("inference_base_url") or "https://inference-api.nousresearch.com/v1").rstrip("/")
MODEL = "deepseek/deepseek-v4.1-flash-1214"
CTX = ssl.create_default_context()
CTX.check_hostname = False
CTX.verify_mode = ssl.CERT_NONE

_lock = threading.Lock()
USAGE = {"prompt": 0, "completion": 0, "cost": 0.0, "calls": 0}

SYS_TABLE = (
    "You prepare an ANSWER to a question about a user's history, but you do NOT answer yet. "
    "First build the EVIDENCE TABLE: one row per relevant mention found in the context, formatted as\n"
    "| date | speaker | verbatim quote (<= 20 words, copied exactly) | item or value | status (done/planned) |\n"
    "List EVERY mention that bears on the question — each occurrence is a row (counting questions need them all). "
    "Put the most recent rows LAST. Never invent a quote that is not in the context. "
    "After the table, add nothing but the row count as TOTAL: N."
)

SYS_T = (
    "You answer from the CONTEXT in one short sentence. Statements the user made about themselves are authoritative facts. "
    "When facts conflict, the most recent one by date/time wins. "
    "For time questions: the question date is given in the CONTEXT (LE LEVIER). Session dates appear as ### YYYY/MM/DD at the top of each block, "
    "and each date is also given as J-N days before the question. Locate the event date(s) in the CONTEXT, then compute the difference "
    "(days/weeks/months) step by step before answering. Count full weeks by dividing days by 7, months by 30, and say the number."
)

SYS_T2 = (
    SYS_T
    + " COUNTING questions (how many, how many times): find every session that mentions the thing, "
      "list them one by one with their date, number them, then give the total — never estimate from memory. "
      "CONFLICTING statements: compare the dates of the two statements, use the one with the LATEST date, and say that date. "
      "PREFERENCE questions (what would the user prefer / like): the answer is what the user said they like, prefer or did before — "
      "search the context for it and answer; never answer 'no record' unless the context truly contains nothing about the user's taste. "
      "TIME arithmetic: write the event date, the question date, the subtraction, then the result."
)

SYS_ANSWER = (
    SYS_T2
    + " An EVIDENCE TABLE prepared from the context is provided above the context. "
      "Use it: count every matching row, take the LATEST date when two values conflict, "
      "and copy the table's numbers. Answer in one short sentence."
)

# Official LongMemEval judge prompt (same as bench/scripts/juge_prompt.py)
TEMPLATE_COMMON = (
    "I will give you a question, a correct answer, and a response from a model. "
    "Please answer yes if the response contains the correct answer. Otherwise, answer no. "
    "If the response is equivalent to the correct answer or contains all the intermediate steps to get the correct answer, you should also answer yes. "
    "If the response only contains a subset of the information required by the answer, answer no. "
)
T_TEMPORAL = TEMPLATE_COMMON + (
    "In addition, do not penalize off-by-one errors for the number of days. "
    "If the question asks for the number of days/weeks/months, etc., and the model makes off-by-one errors "
    "(e.g., predicting 19 days when the answer is 18), the model's response is still correct. "
)
T_UPDATE = (
    "I will give you a question, a correct answer, and a response from a model. Please answer yes if the response contains the correct answer. Otherwise, answer no. "
    "If the response contains some previous information along with an updated answer, the response should be considered as correct as long as the updated answer is the required answer. "
)
T_PREF = (
    "I will give you a question, a rubric for desired personalized response, and a response from a model. "
    "Please answer yes if the response satisfies the desired response. Otherwise, answer no. "
    "The model does not need to reflect all the points in the rubric. The response is correct as long as it recalls and utilizes the user's personal information correctly. "
)


def jp_for(task, q, gold, resp):
    if task == "temporal-reasoning":
        p = T_TEMPORAL
    elif task == "knowledge-update":
        p = T_UPDATE
    elif task == "single-session-preference":
        return (T_PREF + f"\nQuestion: {q}\n\nRubric: {gold}\n\nModel Response: {resp}\n\nIs the model response correct? Answer yes or no only.")
    else:
        p = TEMPLATE_COMMON
    return p + f"\nQuestion: {q}\n\nCorrect Answer: {gold}\n\nModel Response: {resp}\n\nIs the model response correct? Answer yes or no only."


def ask(system, user, mt=70):
    msgs = ([{"role": "system", "content": system}] if system else []) + [{"role": "user", "content": user}]
    payload = {"model": MODEL, "temperature": 0, "max_tokens": mt,
               "reasoning": {"enabled": False}, "messages": msgs}
    req = urllib.request.Request(BASE + "/chat/completions", data=json.dumps(payload).encode(),
                                 headers={"Content-Type": "application/json",
                                          "Authorization": "Bearer " + KEY})
    for a in (1, 2):
        try:
            r = json.load(urllib.request.urlopen(req, timeout=240, context=CTX))
            u = r.get("usage") or {}
            with _lock:
                USAGE["prompt"] += u.get("prompt_tokens", 0)
                USAGE["completion"] += u.get("completion_tokens", 0)
                USAGE["cost"] += u.get("cost", 0) or 0.0
                USAGE["calls"] += 1
            return (r["choices"][0]["message"].get("content") or "").strip()
        except Exception:
            if a == 2:
                return ""
    return ""


def gate(ctx, qt):
    """Drop weak bullet lines (support <= 1) from the three bullet sections."""
    out = []
    sec = None
    for l in ctx.splitlines(keepends=True):
        if l.startswith("### "):
            sec = l[4:].split(" ")[0].upper()
            out.append(l)
            continue
        if sec in ("OBSERVATIONS", "LIGNES", "REGISTRE") and l.startswith("- "):
            if len(set(qt) & set(s0.toks(l))) <= 1:
                continue
        out.append(l)
    return "".join(out)


def sample_indices(n):
    by = {}
    for i, q in enumerate(s0.D):
        by.setdefault(q["question_type"], []).append(i)
    rnd = random.Random(20261229)
    total = len(s0.D)
    picked = []
    for t, ids in sorted(by.items()):
        k = max(1, round(n * len(ids) / total))
        picked += rnd.sample(ids, min(k, len(ids)))
    picked.sort()
    return picked[:n]


def run_arm(ctx, q, arm):
    t0 = time.time()
    tbl = ask(SYS_TABLE, f"CONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 500)
    ans = ask(SYS_ANSWER, f"EVIDENCE TABLE:\n{tbl}\n\nCONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 70)
    o = ask("", jp_for(q["question_type"], q["question"], str(q.get("answer") or ""), ans), 5)
    j = 1 if ("yes" in o.lower() and "no" not in o.lower()) else 0
    return {"ans": str(ans)[:300], "j": j, "juge": str(o)[:80], "len": len(ctx), "t": round(time.time() - t0, 1)}


def run_one(qi):
    q = s0.D[qi]
    # référence du test : plafond 80 000 (le défaut est passé à 40 000 le 29/12)
    os.environ["ANIMA_MAX_CHARS"] = "80000"
    ctx = s0.core_ctx(qi)
    qt = s0.toks(q["question"])
    g = gate(ctx, qt)
    r_full = run_arm(ctx, q, "full")
    r_gate = run_arm(g, q, "gate")
    return {"qi": qi, "type": q["question_type"], "question": q["question"], "gold": str(q.get("answer") or ""),
            "full": r_full, "gate": r_gate,
            "chars_full": len(ctx), "chars_gate": len(g),
            "pct_cut": round(100 * (len(ctx) - len(g)) / max(1, len(ctx)), 1)}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--n", type=int, default=100)
    ap.add_argument("--workers", type=int, default=8)
    ap.add_argument("--out", default=str(ROOT / "bench/logs/stage1_gate_ab.jsonl"))
    a = ap.parse_args()
    s0.D, s0.OCC = s0.load()
    idx = sample_indices(a.n)
    print("sample:", len(idx), "types:", {t: sum(1 for i in idx if s0.D[i]["question_type"] == t) for t in sorted({s0.D[i]["question_type"] for i in idx})}, flush=True)
    t0 = time.time()
    rows = []
    with open(a.out, "w") as f:
        with ThreadPoolExecutor(max_workers=a.workers) as ex:
            for i, r in enumerate(ex.map(run_one, idx), 1):
                rows.append(r)
                f.write(json.dumps(r, ensure_ascii=False) + "\n")
                f.flush()
                if i % 10 == 0:
                    jf = [x["full"]["j"] for x in rows]
                    jg = [x["gate"]["j"] for x in rows]
                    print(f"{i}/{len(idx)} {round(time.time()-t0)}s  full {sum(jf)}/{i}  gate {sum(jg)}/{i}  cost {USAGE['cost']:.3f}$", flush=True)
    jf = [x["full"]["j"] for x in rows]
    jg = [x["gate"]["j"] for x in rows]
    n = len(rows)
    w = sum(1 for a_, b_ in zip(jf, jg) if a_ == 1 and b_ == 0)
    l = sum(1 for a_, b_ in zip(jf, jg) if a_ == 0 and b_ == 1)
    print(f"\nRESULT n={n}  full={sum(jf)}/{n} ({sum(jf)/n:.3f})  gate={sum(jg)}/{n} ({sum(jg)/n:.3f})  full-only={w}  gate-only={l}")
    by = {}
    for x in rows:
        d = by.setdefault(x["type"], [0, 0, 0])
        d[0] += x["full"]["j"]; d[1] += x["gate"]["j"]; d[2] += 1
    for t, (af, ag, nn) in sorted(by.items()):
        print(f"  {t:26s} full {af}/{nn}  gate {ag}/{nn}")
    print("chars: full median", sorted(x["chars_full"] for x in rows)[n // 2], "gate median", sorted(x["chars_gate"] for x in rows)[n // 2],
          "cut median %", sorted(x["pct_cut"] for x in rows)[n // 2])
    print("usage:", USAGE)


if __name__ == "__main__":
    main()

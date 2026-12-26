#!/usr/bin/env python3
"""Tour de table « leur propre système » — 10 modèles forts via le provider Nous.
Question ouverte : « construis TON propre système de gestion mémoire/contexte pour battre
tous les autres — tes idées, tes mécanismes ». 3 échantillons + 1 relance par modèle.
Logs bruts dans enquete_perso/logs/.
"""
import json, ssl, time, threading, urllib.request
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent
OUT = HERE / "enquete_perso"
LOGS = OUT / "logs"
LOGS.mkdir(parents=True, exist_ok=True)

AUTH = json.loads((Path.home() / ".hermes/auth.json").read_text())
_NOUS = AUTH["providers"]["nous"]
KEY = _NOUS.get("agent_key") or _NOUS.get("access_token")
BASE = (_NOUS.get("inference_base_url") or "https://inference-api.nousresearch.com/v1").rstrip("/")
CTX = ssl.create_default_context(); CTX.check_hostname = False; CTX.verify_mode = ssl.CERT_NONE

MODELS = [
    "openai/gpt-6-astra-pro",
    "anthropic/claude-opus-5.6",
    "google/gemini-4-carbon",
    "x-ai/grok-4.7",
    "moonshotai/kimi-k3:US",
    "qwen/qwen4-max",
    "z-ai/glm-5.4",
    "anthropic/claude-sonnet-5.6",
    "openai/gpt-6.3-astra",
    "deepseek/deepseek-v4.1-flash-1214",
]

PROMPT = """You are the architect of your own memory system. Design it from scratch — your own ideas, not a review of anyone else's.

THE TASK. You must make a long-term memory + context management system for a personal AI assistant and beat everyone on LongMemEval-S, the standard long-term memory benchmark. Each of its 500 questions comes with a haystack of roughly 50 past conversation sessions (~500 messages, ~115,000 tokens, with dates) between a user and their assistant. The system receives the question, builds a context from the haystack, and a reader LLM answers in one short sentence (e.g. "You mentioned ..."). A judge says yes or no. Question types: single-session-user, single-session-assistant, single-session-preference, knowledge-update, temporal-reasoning, multi-session.

YOU ARE FREE. You can call as many LLM calls as you want at ingestion/indexing time, store whatever you like (notes, graphs, tables, embeddings, anything), use any index, any selector, any number of steps at query time (be realistic: 1-2 LLM calls at query time is fine), design the context layout entirely as you wish, and instruct the reader however you want. There are no constraints from any existing pipeline — this is your system, built the way you think it should be built.

DESIGN YOUR OWN SYSTEM. Give it a name. Describe in detail:
1. ARCHIVE — what you store (granularity, structure, dates, links, derived data).
2. INDEX + SELECTION — how you find what matters.
3. CONTEXT — what the reader sees, in what form and order, and what you deliberately leave out.
4. READER — what the reader is asked to do, in how many calls, with what output format.
5. MECHANISMS — for each: name, what it does, WHY it works (the causal effect on accuracy), and your estimate of its influence in points.
6. WHY IT WINS — why your design beats existing systems (Zep, Mem0, Mastra, naive RAG, raw long context).
7. FIRST TEST — what you would build first to validate it, and what measured result would falsify it.

Write 900-1300 words. Be concrete and technical."""

FOLLOWUP = """Name the single most non-obvious design decision in your system — the one that makes it win. Explain the reasoning behind it at the mechanism level (why it changes what the reader does), and how you would implement it precisely (inputs, data structures, code or prompt). At most 280 words."""

_lock = threading.Lock()
STAMP = time.strftime("%Y%m%d-%H%M%S")


def chat(model, messages, max_tokens, temperature=0.7):
    base = {"model": model, "temperature": temperature, "messages": messages, "max_tokens": max_tokens}
    variants = [{**base, "reasoning": {"enabled": False}}, base, {**base, "reasoning_effort": "low"}]
    last = None
    out = ("", None, None)
    for payload in variants:
        try:
            req = urllib.request.Request(BASE + "/chat/completions", data=json.dumps(payload).encode(),
                                         headers={"Content-Type": "application/json", "Authorization": "Bearer " + KEY})
            r = json.load(urllib.request.urlopen(req, timeout=300, context=CTX))
            msg = r["choices"][0]["message"]
            content = msg.get("content") or ""
            out = (content, r.get("usage"), None)
            last = None
            if content.strip():
                return out
        except Exception as e:
            last = f"{type(e).__name__}: {e}"
            time.sleep(1.5)
    if not out[0]:
        try:
            big = {**base, "max_tokens": max(3000, max_tokens * 2)}
            req = urllib.request.Request(BASE + "/chat/completions", data=json.dumps(big).encode(),
                                         headers={"Content-Type": "application/json", "Authorization": "Bearer " + KEY})
            r = json.load(urllib.request.urlopen(req, timeout=300, context=CTX))
            out = (r["choices"][0]["message"].get("content") or "", r.get("usage"), None)
            last = None if out[0] else last
        except Exception as e:
            last = f"{type(e).__name__}: {e}"
    return out[0], out[1], last


def slug(m):
    return m.replace("/", "_").replace(":", "_")


def run_one(args):
    model, k = args
    t0 = time.time()
    content, usage, err = chat(model, [{"role": "user", "content": PROMPT}], 1500)
    rec = {"model": model, "sample": k, "phase": "main", "ts": STAMP, "prompt": PROMPT,
           "content": content, "usage": usage, "error": err}
    (LOGS / f"{slug(model)}_s{k}_main.json").write_text(json.dumps(rec, ensure_ascii=False, indent=1))
    follow, u2, e2 = "", None, None
    if content and not err:
        msgs = [{"role": "user", "content": PROMPT}, {"role": "assistant", "content": content},
                {"role": "user", "content": FOLLOWUP}]
        follow, u2, e2 = chat(model, msgs, 600)
        (LOGS / f"{slug(model)}_s{k}_followup.json").write_text(json.dumps(
            {"model": model, "sample": k, "phase": "followup", "ts": STAMP, "followup": FOLLOWUP,
             "content": follow, "usage": u2, "error": e2}, ensure_ascii=False, indent=1))
    with _lock:
        with open(OUT / "index.jsonl", "a") as f:
            f.write(json.dumps({"model": model, "sample": k, "chars_main": len(content), "chars_follow": len(follow),
                                "usage_main": usage, "usage_follow": u2, "error": err or e2,
                                "seconds": round(time.time() - t0, 1)}) + "\n")
    print(f"… {model} s{k} {len(content)} car. {len(follow)} car. {round(time.time()-t0,1)}s", flush=True)


def main():
    jobs = [(m, k) for m in MODELS for k in range(3)]
    print(f"{len(jobs)} tâches, 6 fils", flush=True)
    with ThreadPoolExecutor(max_workers=6) as ex:
        list(ex.map(run_one, jobs))
    rows = [json.loads(l) for l in (OUT / "index.jsonl").read_text().splitlines()]
    tot = sum((r.get("usage_main") or {}).get("cost", 0) + (r.get("usage_follow") or {}).get("cost", 0) for r in rows)
    print(f"terminé : {len(rows)} tâches, coût {tot:.3f} $", flush=True)


if __name__ == "__main__":
    main()

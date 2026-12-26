#!/usr/bin/env python3
"""Tour de table « mémoire optimale » — 10 modèles forts via le provider Nous.
Chaque modèle, 3 échantillons : une réponse détaillée (max 1100 tokens) + une relance (500).
Les logs bruts (requête, réponse, usage) sont écrits dans enquete_memoire/logs/.
"""
import json, ssl, time, threading, urllib.request
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent
OUT = HERE / "enquete_memoire"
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

PROMPT = """BRIEF. You are consulted as an expert on memory and context management for AI assistants.

Setting (all numbers measured): a personal AI memory system ("ANIMA") is evaluated on LongMemEval-S: 500 questions, 6 types (single-session-user, single-session-assistant, single-session-preference, knowledge-update, temporal-reasoning, multi-session). For each question the haystack is ~48 sessions (~490 messages, ~115k tokens) of a user's conversations with an assistant. The system builds a context from the haystack and a reader LLM answers in one short sentence; the judge is the official yes/no.

Current pipeline (SEL5+T), per question:
- THEME: an LLM-compressed dated observation log of the whole haystack (grouped by date, priority marks), truncated to ~3000 characters;
- LEVIER: the question date, all session dates with "J-N days before the question", gap info;
- VOIX FINE: the most recent sessions, raw with roles (~5k chars);
- ECHOS: full raw text of the 5 sessions selected by a BM25(line) + dense selector (capped at 60,000 chars);
- COLONNES: the 3 last observation lines recalled at the end.

Measured results: 0.817 accuracy on a 120-question paired sample (98/120). Oracle context upper bound (gold always present): 0.858. Coverage: the gold session is among the selected 5 for 114/120 (95%). Error autopsy on 120: 22 errors = 5 out-of-coverage + 1 truncated by the 60k cap + 16-18 "reading" failures where the gold session was fully in the context. Reading-failure shapes: miscounting ("you mentioned 2" instead of 4 or 3), wrong most-recent arbitration (an outdated value wins), refusing preference questions ("I have no record"), wrong date arithmetic.

Stage-1 hypotheses already tested on 120 paired questions, NONE gained (+4 pts threshold, McNemar p<0.10): ±2 context windows (-9.2), neighbouring sessions, session drawers (-2.5), char 4-grams in the selector (+0.0), letting the reader write its own SQL over the haystack (-2.5), richer prompt instructions (+0.0 - the reader does not apply method rules), a dream/insight layer (-4.2).

Constraints: local, single user, free/open-source; the core is deterministic (no LLM inside the core), so any LLM step costs elsewhere; contexts of 60k characters are already sent to the reader.

QUESTION. Propose your optimal memory/context-management model for this setting. For every mechanism you propose: name it, say what it does, WHY it should work (the causal effect on the reader's accuracy), the expected effect size if you can, and the priority order. Cover at least: what to archive and how (granularity, dates, links), what the selector should do, what blocks the reader must see and in which order, and how to fix the four failure shapes above. Be concrete and exhaustive; you may contradict the prior experiments stated above, but say why they failed. End with the 3 changes you would test first."""

FOLLOWUP = """Take the single change you would test first. Explain exactly how to implement it in this pipeline (inputs, deterministic code, prompt change), why it would fix the named failure shape, and what measured result on the 120 paired questions would falsify your hypothesis. Answer in at most 300 words."""

_lock = threading.Lock()
STAMP = time.strftime("%Y%m%d-%H%M%S")


def chat(model, messages, max_tokens, temperature=0.7, reasoning=False):
    base = {"model": model, "temperature": temperature, "messages": messages, "max_tokens": max_tokens}
    variants = [base] if reasoning else [{**base, "reasoning": {"enabled": False}}, base]
    last = None
    for payload in variants:
        for attempt in (1, 2):
            try:
                req = urllib.request.Request(BASE + "/chat/completions", data=json.dumps(payload).encode(),
                                             headers={"Content-Type": "application/json", "Authorization": "Bearer " + KEY})
                r = json.load(urllib.request.urlopen(req, timeout=240, context=CTX))
                return r["choices"][0]["message"].get("content") or "", r.get("usage"), None
            except Exception as e:
                last = f"{type(e).__name__}: {e}"
                time.sleep(2 * attempt)
    return "", None, last


def slug(m):
    return m.replace("/", "_").replace(":", "_")


def run_one(args):
    model, k = args
    t0 = time.time()
    content, usage, err = chat(model, [{"role": "user", "content": PROMPT}], 1100)
    if not content and not err:
        content, usage, err = chat(model, [{"role": "user", "content": PROMPT}], 4000, reasoning=True)
    rec = {"model": model, "sample": k, "phase": "main", "ts": STAMP, "prompt": PROMPT,
           "content": content, "usage": usage, "error": err}
    (LOGS / f"{slug(model)}_s{k}_main.json").write_text(json.dumps(rec, ensure_ascii=False, indent=1))
    follow = ""
    u2 = None
    e2 = None
    if content and not err:
        msgs = [{"role": "user", "content": PROMPT}, {"role": "assistant", "content": content},
                {"role": "user", "content": FOLLOWUP}]
        follow, u2, e2 = chat(model, msgs, 500)
        if not follow and not e2:
            follow, u2, e2 = chat(model, msgs, 2000, reasoning=True)
        rec2 = {"model": model, "sample": k, "phase": "followup", "ts": STAMP, "followup": FOLLOWUP,
                "content": follow, "usage": u2, "error": e2}
        (LOGS / f"{slug(model)}_s{k}_followup.json").write_text(json.dumps(rec2, ensure_ascii=False, indent=1))
    with _lock:
        with open(OUT / "index.jsonl", "a") as f:
            f.write(json.dumps({"model": model, "sample": k, "chars_main": len(content), "chars_follow": len(follow),
                                "usage_main": usage, "usage_follow": u2, "error": err or e2,
                                "seconds": round(time.time() - t0, 1)}) + "\n")
    return model, k, len(content), err


if __name__ == "__main__":
    jobs = [(m, k) for m in MODELS for k in range(3)]
    print("appels:", len(jobs), "×2 (réponse + relance)", flush=True)
    ok = 0
    with ThreadPoolExecutor(max_workers=6) as ex:
        for i, (model, k, n, err) in enumerate(ex.map(run_one, jobs), 1):
            print(f"… {i}/{len(jobs)} {model} s{k} {n} car." + (f" ERREUR {err}" if err else ""), flush=True)
            ok += 0 if err else 1
    print("terminé :", ok, "/", len(jobs))

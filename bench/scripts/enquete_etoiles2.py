#!/usr/bin/env python3
"""Tour de table « étoiles 2 » — 10 modèles forts (provider Nous), 25/12 au soir.
Question : que doit ajouter le CŒUR d'Anima Studio (mécanismes) pour passer de 81,4 à 96 %+.
Prompt complet : enquete_etoiles2/PROMPT.txt (inclut l'architecture réelle d'Anima Studio).
1 échantillon par modèle + 1 relance. Logs : enquete_etoiles2/logs/.
"""
import json, ssl, time, threading, urllib.request
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent
OUT = HERE / "enquete_etoiles2"
LOGS = OUT / "logs"
LOGS.mkdir(parents=True, exist_ok=True)
PROMPT = (OUT / "PROMPT.txt").read_text()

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

FOLLOWUP = ("Of everything you proposed, name the single change to the ANIMA Studio CORE (not the "
            "prompt) that would raise MULTI-SESSION and TEMPORAL accuracy the most. Give the data "
            "structure and the algorithm, step by step, and the exact expected number. Max 300 words.")

_lock = threading.Lock()
STAMP = time.strftime("%Y%m%d-%H%M%S")


def chat(model, messages, max_tokens, temperature=0.7):
    base = {"model": model, "temperature": temperature, "messages": messages, "max_tokens": max_tokens}
    variants = [{**base, "reasoning": {"enabled": False}}, base, {**base, "reasoning_effort": "low"}]
    out = ("", None, None)
    last = None
    for payload in variants:
        try:
            req = urllib.request.Request(BASE + "/chat/completions", data=json.dumps(payload).encode(),
                                         headers={"Content-Type": "application/json", "Authorization": "Bearer " + KEY})
            r = json.load(urllib.request.urlopen(req, timeout=420, context=CTX))
            content = r["choices"][0]["message"].get("content") or ""
            out = (content, r.get("usage"), None)
            if content.strip():
                return out
        except Exception as e:
            last = f"{type(e).__name__}: {e}"
            time.sleep(1.5)
    if not out[0]:
        try:
            big = {**base, "max_tokens": max(3000, max_tokens * 2), "reasoning": {"effort": "low"}}
            req = urllib.request.Request(BASE + "/chat/completions", data=json.dumps(big).encode(),
                                         headers={"Content-Type": "application/json", "Authorization": "Bearer " + KEY})
            r = json.load(urllib.request.urlopen(req, timeout=420, context=CTX))
            out = (r["choices"][0]["message"].get("content") or "", r.get("usage"), None)
            last = None
        except Exception as e:
            last = f"{type(e).__name__}: {e}"
    return out[0], out[1], last


def slug(m):
    return m.replace("/", "_").replace(":", "_")


def run_one(model):
    t0 = time.time()
    content, usage, err = chat(model, [{"role": "user", "content": PROMPT}], 2600)
    rec = {"model": model, "phase": "main", "ts": STAMP, "content": content, "usage": usage, "error": err}
    (LOGS / f"{slug(model)}_main.json").write_text(json.dumps(rec, ensure_ascii=False, indent=1))
    follow, u2, e2 = "", None, None
    if content and not err:
        msgs = [{"role": "user", "content": PROMPT}, {"role": "assistant", "content": content},
                {"role": "user", "content": FOLLOWUP}]
        follow, u2, e2 = chat(model, msgs, 900)
        (LOGS / f"{slug(model)}_followup.json").write_text(json.dumps(
            {"model": model, "phase": "followup", "ts": STAMP, "content": follow, "usage": u2, "error": e2},
            ensure_ascii=False, indent=1))
    with _lock:
        with open(OUT / "index.jsonl", "a") as f:
            f.write(json.dumps({"model": model, "chars_main": len(content), "chars_follow": len(follow),
                                "usage_main": usage, "usage_follow": u2, "error": err or e2,
                                "seconds": round(time.time() - t0, 1)}) + "\n")
    print(f"… {model} {len(content)} car. {len(follow)} car. {round(time.time()-t0,1)}s", flush=True)


def main():
    print(f"{len(MODELS)} modèles, prompt {len(PROMPT)} car.", flush=True)
    with ThreadPoolExecutor(max_workers=5) as ex:
        list(ex.map(run_one, MODELS))
    rows = [json.loads(l) for l in (OUT / "index.jsonl").read_text().splitlines()]
    tot = sum((r.get("usage_main") or {}).get("cost", 0) + (r.get("usage_follow") or {}).get("cost", 0) for r in rows)
    print(f"terminé : {len(rows)} modèles, coût {tot:.3f} $", flush=True)


if __name__ == "__main__":
    main()

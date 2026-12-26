#!/usr/bin/env python3
"""Rattrapage : les modèles qui raisonnent dans max_tokens (GLM, Gemini) avec un plafond plus haut."""
import json, ssl, time, urllib.request
from pathlib import Path

import enquete_memoire as E


def chat_big(model, messages, max_tokens, temperature=0.7):
    payload = {"model": model, "temperature": temperature, "messages": messages, "max_tokens": max_tokens, "reasoning": {"enabled": False}}
    payload.pop("reasoning")  # pas de champ reasoning : refusé par ces backends
    req = urllib.request.Request(E.BASE + "/chat/completions", data=json.dumps(payload).encode(),
                                 headers={"Content-Type": "application/json", "Authorization": "Bearer " + E.KEY})
    try:
        r = json.load(urllib.request.urlopen(req, timeout=300, context=E.CTX))
        return r["choices"][0]["message"].get("content") or "", r.get("usage"), None
    except Exception as e:
        return "", None, f"{type(e).__name__}: {e}"


JOBS = [("z-ai/glm-5.4", k, 5000) for k in range(3)] + [("google/gemini-4-carbon", k, 9000) for k in (0, 1)]
for model, k, mx in JOBS:
    content, usage, err = chat_big(model, [{"role": "user", "content": E.PROMPT}], mx)
    rec = {"model": model, "sample": k, "phase": "main", "ts": E.STAMP, "prompt": E.PROMPT,
           "content": content, "usage": usage, "error": err, "retry_max_tokens": mx}
    (E.LOGS / f"{E.slug(model)}_s{k}_main.json").write_text(json.dumps(rec, ensure_ascii=False, indent=1))
    follow, u2, e2 = "", None, None
    if content:
        msgs = [{"role": "user", "content": E.PROMPT}, {"role": "assistant", "content": content},
                {"role": "user", "content": E.FOLLOWUP}]
        follow, u2, e2 = chat_big(model, msgs, max(1500, mx // 2))
        rec2 = {"model": model, "sample": k, "phase": "followup", "ts": E.STAMP, "followup": E.FOLLOWUP,
                "content": follow, "usage": u2, "error": e2}
        (E.LOGS / f"{E.slug(model)}_s{k}_followup.json").write_text(json.dumps(rec2, ensure_ascii=False, indent=1))
    print(model, k, len(content), len(follow), err or e2 or "", flush=True)
    with open(E.OUT / "index.jsonl", "a") as f:
        f.write(json.dumps({"model": model, "sample": k, "chars_main": len(content), "chars_follow": len(follow),
                            "usage_main": usage, "usage_follow": u2, "error": err or e2, "repair": True}) + "\n")

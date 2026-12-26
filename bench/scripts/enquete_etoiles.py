#!/usr/bin/env python3
"""Tour de table « étoiles » — 10 modèles forts (provider Nous).
Question : comment passer de 81,4 % à 96 %+ sur LongMemEval-S (500 q) avec un moteur
déterministe SANS LLM dans le cœur, lecteur = petit modèle flash.
On donne tout : architecture, chiffres, 9 échecs réels, ce qui a déjà été testé, la concurrence.

3 échantillons + 1 relance par modèle. Logs : enquete_etoiles/logs/.
Usage : python3 enquete_etoiles.py
"""
import json, ssl, time, threading, urllib.request
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent
OUT = HERE / "enquete_etoiles"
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

# ---- les échecs réels (question | or | réponse rendue) --------------------------------
D = json.loads((HERE / "longmemeval_s_cleaned.json").read_text())
R = {r["qi"]: r for r in map(json.loads, (HERE / "bench_v57_full.jsonl").open())}
PICK = [(71, "multi-session"), (72, "multi-session"), (75, "multi-session"),
        (242, "temporal-reasoning"), (249, "temporal-reasoning"),
        (135, "single-session-preference"), (137, "single-session-preference"),
        (368, "knowledge-update"), (369, "knowledge-update")]
lines = []
for n, (qi, _) in enumerate(PICK, 1):
    q, r = D[qi], R[qi]
    lines.append(f"{n}. [{q['question_type']}] Q: {q['question']}\n   GOLD: {str(q.get('answer'))[:260]}\n   OURS: {r['ans'][:260]}")
EXAMPLES = "\n".join(lines)

SYS_T2 = (
    "You answer from the CONTEXT in one short sentence. Statements the user made about themselves are authoritative facts. "
    "When facts conflict, the most recent one by date/time wins. For time questions: the question date is given in the CONTEXT (LE LEVIER). "
    "Session dates appear as ### YYYY/MM/DD at the top of each block, and each date is also given as J-N days before the question. "
    "Locate the event date(s) in the CONTEXT, then compute the difference (days/weeks/months) step by step before answering. "
    "Count full weeks by dividing days by 7, months by 30, and say the number. "
    "COUNTING questions (how many, how many times): find every session that mentions the thing, list them one by one with their date, "
    "number them, then give the total — never estimate from memory. CONFLICTING statements: compare the dates of the two statements, "
    "use the one with the LATEST date, and say that date. PREFERENCE questions (what would the user prefer / like): the answer is what "
    "the user said they like, prefer or did before — search the context for it and answer; never answer 'no record' unless the context "
    "truly contains nothing about the user's taste. TIME arithmetic: write the event date, the question date, the subtraction, then the result."
)

PROMPT = f"""You are one of the ten strongest models in the world. We need your concrete engineering advice on ONE system. You get every fact.

## THE SYSTEM
ANIMA is a local, single-user, deterministic memory engine (Rust). Its CORE has NO LLM: BM25 lexical index, dated atomic facts, supersession chains (an older value is never erased: it is marked as replaced), day ordinals [jN], a "dossier" command, a compact "wake" text. An LLM ("the reader") only READS the material the engine assembles and answers in one short sentence. We are forbidden to put an LLM inside selection, scoring, counting, date arithmetic or answer composition. Ingestion-time LLM calls ARE allowed (we already spend one per haystack).

## THE BENCHMARK — LongMemEval-S, complete 500-question run
Each question comes with its own haystack: ~50 past sessions between a user and an assistant (~500 messages, ~115k tokens, all dated). Six types and counts: single-session-user 70, single-session-assistant 56, single-session-preference 30, knowledge-update 78, temporal-reasoning 133, multi-session 133. Each question has a question_date.

WE SCORED 407 / 500 = 81.4 %.
By type:
- single-session-user        69/70   98.6 %
- single-session-assistant   55/56   98.2 %
- knowledge-update           69/78   88.5 %
- temporal-reasoning        103/133  77.4 %
- single-session-preference  21/30   70.0 %
- multi-session              90/133  67.7 %
93 failures: multi-session 43, temporal-reasoning 30, preference 9, knowledge-update 9, user 1, assistant 1.

## WHAT THE PIPELINE DOES, per question
INGESTION (once per haystack): an LLM (deepseek flash) reads the haystack and writes a dated observation log — one line per important fact, grouped by date, priority emoji (red=important, yellow=to verify, green=info) — condensed to at most 120 lines.

AT QUERY TIME (deterministic core + two LLM calls, both to deepseek-v4.1-flash, temperature 0):
1. BM25 over every line of the haystack (k1=1.2, b=0.75, 5-term query expansion) -> top 30 lines.
2. Session selection: normalized BM25 score per session + 0.5 x cosine (dense embeddings) -> keep the top 5 sessions.
3. The context given to the reader (~18-20k tokens), in this order:
   - THEME — OBSERVATIONS: the compressed observation log (capped to 3,056 chars);
   - LE LEVIER — date anchors (question date, first/last date);
   - VOIX FINE — the most recent sessions;
   - ECHOS — the 5 selected sessions, FULL text with roles, capped to 60k chars;
   - PIECES — the top 20 BM25 lines of the whole haystack, dated, newest first;
   - COLONNES D'ANGLE — the last 3 lines of the observation log.
   Every date YYYY-MM-DD is annotated with its day ordinal [jN]; a note says the gap between two dates is j2 - j1.
4. Reading happens in TWO calls:
   - Call 1 writes an EVIDENCE TABLE, one row per mention: | date | speaker | verbatim quote (<=20 words, copied exactly) | item or value | status (done/planned) | . It must list EVERY mention, most recent rows LAST, never invent a quote, and finish with TOTAL: N. The reader does not answer in call 1.
   - Call 2 answers in one short sentence from the table + the context. Its system prompt, verbatim:
"{SYS_T2}"

The judge is the same flash model with the official LongMemEval judge prompt.

## REAL FAILURES (question | gold answer | what we answered)
{EXAMPLES}

## WHAT WE ALREADY TESTED on top of this two-pass (120-question sample, 3 runs each; baseline 88.1 % on that sample)
- evidence table (call 1 writes it, call 2 answers): +6.9 pts on sample A and +6.1 pts on a fresh sample B — the only win so far
- routing the call-2 prompt by question type (regex, or oracle type): -3.3 / -0.3
- attaching every matching user line from all ~48 sessions for counting questions: -0.3
- wider session selection (k=8 instead of 5): +0.8 (not significant)
- a third call verifying the answer against the table: -0.6
- truncating assistant turns to 250 chars: -1.9
- deterministic count/date table computed by the core and handed to the reader: -0.3
- resolving relative dates inline ("yesterday" -> dated): -0.8
- answering from the table ONLY (no context): -2.5
- verdict column per row (INCLUS / PERIME / DOUBLON / PLAN / HORS-SUJET): -1.7
- longer verbatim quote (40 words instead of 20): -2.2
- four status values (FAIT / PLAN / HYPOTHETIQUE / CORRIGE): -0.9
- earlier, on the plain prompt: +/-2-turn window around the winning line -9.2; summary "constellation" +1.7 (ns); "tiroirs" (hand-written drawers) -2.5; 4-gram index 0.0; SQL agent -2.5; prompt without the table 0.0.
Lesson so far: once the reader writes the table, adding material or instructions on top is neutral or negative.

## WHERE THE COMPETITION STANDS (LongMemEval-S, published)
- ContextStream 96.8 % (Claude Opus 5.5 reader, GPT-4o judge)
- agentmemory 96.2 % (Opus 4.6)
- PwC Chronos 95.6 %
- Mastra (Observational Memory) 94.87 % (gpt-5-mini)
- Mem0 94.4 %
- supermemory 94.0 % (Claude Sonnet 5.5)
- ByteRover 92.8 %
- Zep 90.2 % (gpt-5.4 reader AND judge); 71.2 % in an independent run with GPT-4o
- raw full-context baseline 60.2 % (GPT-4o)

## CONSTRAINTS
- Engine deterministic, no LLM in the core. The reader stays a CHEAP flash model — we cannot afford a frontier reader and do not want one.
- Ingestion-time LLM calls are allowed if the gain justifies the cost.
- Local, single-user, free where possible; files are the truth.
- Our bench cycle: a change is tested on 120 questions x 3 runs (~0.7 $), then confirmed on a fresh 120.

## YOUR TASK
Give us the roadmap from 81.4 % to the top (96 %+), realistically. For the four gap classes, IN THIS ORDER (multi-session 43 errors, temporal-reasoning 30, preference 9, knowledge-update 9):
- the mechanism (name it) and what it changes in the pipeline above,
- why it would work on THESE failures (causal effect),
- how to implement it deterministically (data structures, algorithms, code or prompt),
- expected gain in points and cost,
- what could go wrong.
Then rank all your proposals and name the SINGLE first test you would run, with the exact number you expect.
Write 900-1400 words. Be concrete: we will implement exactly what you say."""

FOLLOWUP = ("Of everything you proposed, name the single change that would raise MULTI-SESSION accuracy the most. "
            "Give the data structure and the algorithm or prompt, step by step, and the exact expected number. Max 300 words.")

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
            r = json.load(urllib.request.urlopen(req, timeout=300, context=CTX))
            content = r["choices"][0]["message"].get("content") or ""
            out = (content, r.get("usage"), None)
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
            last = None
        except Exception as e:
            last = f"{type(e).__name__}: {e}"
    return out[0], out[1], last


def slug(m):
    return m.replace("/", "_").replace(":", "_")


def run_one(args):
    model, k = args
    t0 = time.time()
    content, usage, err = chat(model, [{"role": "user", "content": PROMPT}], 2200)
    rec = {"model": model, "sample": k, "phase": "main", "ts": STAMP, "prompt": PROMPT,
           "content": content, "usage": usage, "error": err}
    (LOGS / f"{slug(model)}_s{k}_main.json").write_text(json.dumps(rec, ensure_ascii=False, indent=1))
    follow, u2, e2 = "", None, None
    if content and not err:
        msgs = [{"role": "user", "content": PROMPT}, {"role": "assistant", "content": content},
                {"role": "user", "content": FOLLOWUP}]
        follow, u2, e2 = chat(model, msgs, 900)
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
    (OUT / "PROMPT.txt").write_text(PROMPT)
    jobs = [(m, k) for m in MODELS for k in range(3)]
    print(f"{len(jobs)} tâches, 6 fils — prompt {len(PROMPT)} car.", flush=True)
    with ThreadPoolExecutor(max_workers=6) as ex:
        list(ex.map(run_one, jobs))
    rows = [json.loads(l) for l in (OUT / "index.jsonl").read_text().splitlines()]
    tot = sum((r.get("usage_main") or {}).get("cost", 0) + (r.get("usage_follow") or {}).get("cost", 0) for r in rows)
    print(f"terminé : {len(rows)} tâches, coût {tot:.3f} $", flush=True)


if __name__ == "__main__":
    main()

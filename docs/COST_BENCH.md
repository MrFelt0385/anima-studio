# Cost benchmark — measuring the price of one identical memory task

Status: protocol drafted 28 Dec 2026, not yet run. Every number below that we already
have comes from our own past runs (docs/LME_PRIORITES.md); everything else is to measure.

Goal: give a defensible, auditable comparison of what one same task costs when the
memory work is done by Anima Studio vs the other solutions on the market — tokens
billed by the provider, converted to dollars, divided by the number of correct answers.

## 1. What can be measured exactly — and what cannot

| class | examples | usage tokens visible? | verdict |
|---|---|---|---|
| API-first engines | Anima Studio, Mem0, Zep/Graphiti, Letta, naive RAG, full-context | yes: every call returns `prompt_tokens` / `completion_tokens` | exact, auditable |
| consumer assistants | ChatGPT memory, Claude, Gemini, Le Chat | no: memory injection is opaque, billed by subscription | not measurable per request — quote their published benchmarks only, with the caveat |

So the head-to-head table covers the API-first class only. For the consumer assistants
we cite published figures (LoCoMo, LongMemEval) in a separate, unequally rigorous column
and say so explicitly.

## 2. The identical task

One dataset, one generator model, one judge, one temperature (0), one date of run.

- Dataset: **LongMemEval-S, the 500 questions** already instrumented in `bench/scripts/`
  (haystack sessions, official judge prompt `juge_prompt.py`).
  Subset option for budget: 100 questions drawn at fixed step, stratified by the 6
  question types, decided once and written to a JSON so every solution gets the same one.
- Generator: `deepseek-v4.1-flash-1214` (Nous) for every solution — same model, so the
  only variable is the memory layer. A second pass on the local model (after the Mac
  mini, Qwen 4 35B A3B) is possible and free of credits, but then local is the
  generator for everyone too — never mix.
- Judge: the official judge (same model, temperature 0), exactly as in bench500.py.
- Ingestion cost is reported separately from query cost (building the memory once vs
  answering one question), because only the second is paid per use.

## 3. Solutions compared

| id | memory layer | notes |
|---|---|---|
| S0 | none (question alone) | floor: shows what memory is worth at all |
| S1 | full context in the window | all haystack sessions, no retrieval |
| S2 | naive RAG | chunks + BM25 (and embeddings if cheap), top-k = 12 like bench500 |
| S3 | Anima Studio | the real thing: wake packet + context lines, current binary |
| S4 | Mem0 | open source / cloud, same generator |
| S5 | Zep / Graphiti | open source, same generator |
| S6 | Letta (MemGPT) | open source, same generator |
| S7 | consumer assistants | published scores only, not a measured row |

## 4. The numbers to publish

For each solution, over the same questions:

1. `tokens_in` and `tokens_out` per question — from the provider's `usage` field, mean
   and median.
2. `cost_usd` per question = tokens × the day's published price of the model.
3. `score` = % correct by the official judge (n and denominator always shown).
4. **`cost_per_correct` = total cost / number of correct answers.** This is the headline
   metric: cheap and wrong does not count.
5. `latency_ms` p50, and `ingest_cost_usd` separately.
6. All raw rows kept (`bench/logs/cout_<solution>_<date>.jsonl`) so anyone can recount.

Sampling error for the score is binomial: ±4.4 pts on 500 questions, ±10 pts on 50.
A 100-question stratified subset gives ±10 pts — enough for an order of magnitude, not
for a podium between two close engines.

## 5. Budget

Known from our own runs on the full 500 (docs/LME_PRIORITES.md): Anima Studio cost
**$2.47** for 430/500 (v61), **$2.19** for 370/500 (v62), **$2.28 + $1.98 ingestion**
for 420/500. Note the ingestion line: it is paid once per memory build, not per query.
Full-context and the other engines are unknown and will be measured on the
100-question subset first.

- Pilot (100 questions × 6 engines + judge): cap at **$10**, stop and report the partial
  table if the cap is reached.
- Full 500 × 6 engines + judge: only after the pilot shows a gap worth proving.
- Everything deterministic (counting tokens of the Anima packet over the subset, writing
  the harness, pulling the engines' repos, reading their published numbers) is free.

## 6. Free work that can be done before credits reload (5 Jan)

- [ ] Freeze the 100-question stratified subset (JSON) and the 500-question list hash.
- [ ] Write `bench/scripts/bench_cout.py`: one loop, one JSONL schema, reads the
      `usage` field, writes one row per question, computes §4 from the rows (no LLM).
- [ ] Measure with no model call the Anima packet size over the subset (chars and a
      stated token estimate; the exact count comes from `usage` at run time).
- [ ] Clone Mem0, Zep/Graphiti, Letta; pin versions; check each runs with the OpenAI-
      compatible base URL of the Nous provider.
- [ ] Collect the published numbers (LoCoMo, LongMemEval) of S4–S7 with their exact
      configuration, for the "quoted" column.

## 7. What would count as confirming our result

S3 (Anima Studio) wins on `cost_per_correct` against S1 (full context) and S2 (naive
RAG) by a margin larger than the sampling error, at equal or better score. A win
against a commercial engine is a bonus; a loss against any of them is a finding we
publish as it is.

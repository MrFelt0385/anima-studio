# Third-party judge & ablation (V2.3, 25 Dec 2026)

## Why

The 81.4 % (407/500) headline is measured with the **same model as reader and judge**
(`deepseek-v4.1-flash`, official LongMemEval yes/no prompt). Honest, but self-judged.
This pass re-scores the same 500 answers with two independent judges from other families.

## Judges (identical official prompt, temperature 0)

| Judge | Score |
|---|---|
| Reader-judge (deepseek-v4.1-flash) | **407/500 = 81.4 %** |
| Claude Sonnet 5.6 | **379/500 = 75.8 %** |
| Gemini 4 Neon | **387/500 = 77.4 %** |
| Strict consensus (all three say yes) | 375/500 = 75.0 % |

By question type:

| Type | n | Reader-judge | Claude | Gemini |
|---|---|---|---|---|
| single-session-user | 70 | 98.6 % | 94.3 % | 97.1 % |
| single-session-assistant | 56 | 98.2 % | 96.4 % | 96.4 % |
| knowledge-update | 78 | 88.5 % | 87.2 % | 87.2 % |
| temporal-reasoning | 133 | 77.4 % | 74.4 % | 75.2 % |
| multi-session | 133 | 67.7 % | 63.2 % | 64.7 % |
| single-session-preference | 30 | 70.0 % | 26.7 % | 36.7 % |

The two third-party judges agree with each other on 96.8 % of items (375 both-yes, 109 both-no).
They reject 17 answers the reader-judge accepted; the reverse never happens. The reader-judge
is lenient by 4–6 points overall, and the gap is concentrated in **single-session-preference**
(open rubric judged strictly).

**Honest headline:** 75.8 %–81.4 % depending on the judge; the strict three-judge consensus is 75.0 %.
The README now says so.

## Cost

| Run | Cost |
|---|---|
| Claude Sonnet 5.6 judge, 500 items | $0.37 |
| Gemini 4 Neon judge, 500 items | $1.36 |
| (first Gemini attempt, empty answers because reasoning ate max_tokens — dropped) | $0.93 |
| Ablation without the evidence table, 500 items (reader) | $1.11 |
| Claude judge on the without-table answers | $0.37 |

Method: the re-scoring scripts live with the private bench harness (same official judge prompt,
temperature 0, one call per item, 500 items).


## Ablation — with / without the evidence table (500 questions)

Same reader, same context (E1-10), same judge prompts; only the two-pass evidence table
is removed.

| Configuration | Reader-judge | Claude Sonnet 5.6 |
|---|---|---|
| with evidence table (E1-11) | 407/500 = 81.4 % | 379/500 = 75.8 % |
| without | 399/500 = 79.8 % | 364/500 = 72.8 % |
| delta | +1.6 pts | +3.0 pts (McNemar 35 vs 20 discordant, p = 0.058) |

The table still helps, but the +6.9 pts measured on the 120-question sample shrinks to
+1.6–3.0 on 500. That is the honest effect size. Files:
`bench_v57_full.sans_tableau.jsonl` and its `.juge_claude-sonnet-5.6.jsonl`.


## DeepSeek family check (25 Dec, evening)

Same 500 answers, same official prompt, other DeepSeek versions as judge:

| Judge | Score | Agreement with reader-judge |
|---|---|---|
| deepseek-v4.1-flash-1214 (reader-judge) | 407/500 = 81.4 % | — |
| deepseek-v4.1-flash-1017 | 410/500 = 82.0 % | 99.0 % |
| deepseek-v4.1-flash | 406/500 = 81.2 % | 99.0 % |
| deepseek-v4-flash-0731 | 373/500 = 74.6 % | 92.8 % |
| deepseek-v4-pro | 378/500 = 75.6 % | — |
| deepseek-v3.2 | 380/500 = 76.0 % | — |
| Claude Sonnet 5.6 | 379/500 = 75.8 % | 94.4 % |
| Gemini 4 Neon | 387/500 = 77.4 % | 95.6 % |

Two camps appear, and the line is the 4.1-flash family, not DeepSeek: the three 4.1-flash
snapshots agree with the reader-judge on 99 % of items and land at 81–82 %; the older
v4-flash-0731, v4-pro and v3.2 land at 75–76 %, exactly where Claude and Gemini are. So the
81.4 % is not a DeepSeek advantage — it is a 4.1-flash judge leniency. Broad consensus
across families is 75–77 %. Cost of the five extra judge runs: $0.38.

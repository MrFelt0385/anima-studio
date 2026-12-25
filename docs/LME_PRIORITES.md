# Where Anima Studio still loses points — LME-S 500

Reference judge: deepseek-v4.1-flash-1214 (the bench judge), **407/500 = 81.4 %**, 93 failures.
(Third-party judges: Claude 391, Gemini 389, v4.1-flash-1017 410 — see `JUGE_TIERS.md`.)

| Type | n | ok | fails | share of all failures |
|---|---|---|---|---|
| multi-session | 133 | 90 (67.7 %) | 43 | 46 % |
| temporal-reasoning | 133 | 103 (77.4 %) | 30 | 32 % |
| single-session-preference | 30 | 21 (70.0 %) | 9 | 10 % |
| knowledge-update | 78 | 69 (88.5 %) | 9 | 10 % |
| single-session-user | 70 | 69 (98.6 %) | 1 | 1 % |
| single-session-assistant | 56 | 55 (98.2 %) | 1 | 1 % |

## What the failures look like

- **18 of the 93 failures are absence answers** ("the context contains no record…"): the
  evidence was not in the context at all — retrieval recall, not reasoning.
- **Counting in multi-session**: under-counts dominate (roughly 2 under for 1 over).
- **Preferences**: the reader answers with an inventory or refuses where the rubric expects a
  personalised recommendation.
- **Knowledge-update**: the reader returns the older value when the value changed.

## Remedies tried — v58 experiment (25 Dec)

`bench_v58_remedes.py` re-ran the 93 failures with one remedy per family; every answer is kept
in `logs_remedes_v58.jsonl` (table, remedy payload, answer, judge verdict).

| Remedy | Type | Recovered |
|---|---|---|
| Registry: numbered rows + authoritative `TOTAL: N` | multi-session | 4 / 43 |
| Code-computed day gaps (`COMPUTED` block from the `[jN]` dates) | temporal | 2 / 30 |
| Extracted `USER PREFERENCES` block + mandatory recommendation | preference | 5 / 9 |
| `ACTUEL / PÉRIMÉ` column on the table | knowledge-update | 1 / 9 |
| **Total** | | **12 / 93 → 419/500 = 83.8 % projected** |

Cost: $0.42.

Reading of the logs: the preference remedy works. The temporal and multi-session remedies fail
mostly because the missing evidence is **not in the context** (the wrong or absent date, a
missing occurrence): the computed block is correct but computes from the wrong date. The next
lever is recall (wider session/line selection), then counting by code over the registry.

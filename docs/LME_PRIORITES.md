# Where Anima Studio still loses points — LME-S 500

Reference judge: Claude Sonnet 5.6 (third party), **391/500 = 78.2 %** after re-running the
30 empty replies. 109 failures.

| Type | n | ok | fails | share of all failures |
|---|---|---|---|---|
| multi-session | 133 | 87 (65.4 %) | 46 | 42 % |
| temporal-reasoning | 133 | 100 (75.2 %) | 33 | 30 % |
| single-session-preference | 30 | 14 (46.7 %) | 16 | 15 % |
| knowledge-update | 78 | 68 (87.2 %) | 10 | 9 % |
| single-session-user | 70 | 68 (97.1 %) | 2 | 2 % |
| single-session-assistant | 56 | 54 (96.4 %) | 2 | 2 % |

## What the failures look like

- **18 of the 109 failures are absence answers** ("the context contains no record…"):
  the evidence was not in the context at all. Retrieval recall, not reasoning.
  (temporal 8, multi-session 4, preference 4, knowledge-update 2)
- **51 are numeric disagreements** (counting and date arithmetic). In multi-session,
  21 undercount vs 12 overcount — the reader misses occurrences or double counts them.
- **Preferences (16)**: the reader answers with an inventory or refuses ("no record"),
  where the rubric expects a personalised recommendation.

## Where to aim, in order

1. **Multi-session counting (46 fails, 21 under).** Needs a ledger: serve every occurrence of a
   topic with its date and its age, not a compressed summary. Target 80 % → +19 points → ~82 %.
2. **Temporal reasoning (33 fails, 8 absence).** Give the computed day-gap between dates
   instead of two dates; fill the recall gaps. Target 85 % → +13 points.
3. **Preference capture (16 fails).** Explicitly store "prefere…" facts / user taste lines so the
   reader recommends instead of inventing or refusing. Target 70 % → +7 points.
4. **Knowledge-update (10 fails).** Mark superseded facts as "dépassée" in the wake so the latest
   value wins. Target 95 % → +6 points.

All four to the target would land near **88 %** (Claude judge).

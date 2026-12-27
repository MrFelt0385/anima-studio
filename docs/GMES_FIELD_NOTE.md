# GMES — field note on grading (draft comment for gmes-org/gmes)

Posted 27 Dec 2026: https://github.com/gmes-org/gmes/issues/44
Title: **Field note: grading disagreement is concentrated on one question type — measured**

---

Thanks for putting the draft and the reference runner out there. This is a field note from
one system — not a submission, not a complaint — because the section on independent grading
is where our data says something concrete.

**Setup.** A local memory engine (Rust: append-only journal, dated facts, Markdown topics,
no LLM in the core) answers the 500 LongMemEval-S questions through a fixed two-pass reader
protocol. The answering model (deepseek-v4.1-flash, official prompt, temperature 0) is also
the judge — a self-judged run, the kind the draft rightly refuses for a confirmatory
comparison. Score: 429/500 = 0.858.

**Re-scoring the same 429 answers** — no retrieval trace, same official prompt, temperature 0:

| grader | correct | score |
|---|---:|---:|
| reader (self-judged) | 429/500 | 0.858 |
| Claude Sonnet 5.6 | 390/500 | 0.780 |
| Gemini 4 Neon | 409/500 | 0.818 |

Per question type (correct out of n), in the same order:

| type | n | reader | Claude | Gemini |
|---|---:|---:|---:|---:|
| single-session-user | 70 | 68 | 66 | 68 |
| single-session-assistant | 56 | 51 | 50 | 50 |
| knowledge-update | 78 | 73 | 69 | 71 |
| temporal-reasoning | 133 | 115 | 108 | 110 |
| multi-session | 133 | 93 | 87 | 91 |
| single-session-preference | 30 | 29 | 10 | 19 |

Global pairwise agreement: reader–Claude 461/500 (92.2 %, Cohen's κ 0.74), reader–Gemini
480/500 (96.0 %, κ 0.85), Claude–Gemini 475/500 (95.0 %, κ 0.85). On the 30 preference
questions agreement collapses — reader–Claude 11/30 (37 %), reader–Gemini 20/30 (67 %) —
while off those 30 the three graders stay within a few points of each other
(400/470, 380/470, 390/470).

**Two small additions this suggests for the reporting rules:**

1. **Report grading disagreement per question type** (or per question in the packet), not
   only a single overall agreement rate or κ. One type in six carried the gap here;
   averaged over the suite it reads as a 7.8-point gap (0.858 vs 0.780) whose origin is
   invisible.
2. **Name the rubric for recommendation / preference answers** in the grading
   instructions. "Would a user find this helpful" is the sentence where our reader and two
   frontier judges split hard (the reader accepts the recommendation; the judges check a
   detail against the transcript). One line would not remove the bias — it would make it
   visible and comparable across labs.

Not a change request — an observation to file. Per-question numbers and the protocol:
https://github.com/MrFelt0385/anima-studio/blob/main/docs/RESEARCH.md

# Repérage dans le temps — the formal background of the date translator

`temps.rs` turns an expression of time into a set of days. This note puts each family of
expressions on an established object, so that a new expression is added as an instance of
a known operator — not as an ad-hoc rule.

## 1. Four objects (TimeML / TIMEX3 / SUTime)

TimeML (Pustejovsky et al., 2003) and its TIMEX3 annotation define what a temporal
expression can denote: **DATE** (a point or a span of the calendar), **TIME** (a point in a
day), **DURATION** (an amount of intervening time, written in ISO 8601 form `P3D`), **SET**
(a periodic set: « every Monday »). SUTime (Chang & Manning, 2012) adds **Interval** (a
composite of two endpoints) and resolves every relative expression against a **reference
date** supplied with the document.

That is our contract: `comprendre(question, today)` takes the reference date as an argument
and never reads a clock — the SUTime rule.

In `temps.rs` today:

- DATE → `Quand::Fenetre { du, au }`, `du == au` for one day. A month or a year is a span:
  « mai 2025 » = [2025-05-01, 2025-05-31], never a fake mid-May day.
- DURATION → a translation applied to a date (`il y a N jours`, `N days ago`).
- SET → `Quand::Ensembles { jours }` : « tous les lundis », « chaque mardi », « every Monday »
  (0 = lundi … 6 = dimanche), the reader filters the lines on that weekday.

## 2. Reichenbach: S, E, R

Reichenbach (1947) distinguishes three times in a sentence: the time of speech **S**, the
time of the event **E**, and the reference time **R**. The order of S, E, R gives tense.
For a question, R is the time the question talks about — « le lendemain » is the day after
**R**, not after S.

Our translator only knows the anchor S (= `today`). That is enough for `il y a 3 jours`
(S − 3) and `en mai 2025`. It is not enough for expressions whose R is an event (see §6).

## 3. Allen's interval algebra: 13 relations

Allen (1983) takes the interval as primitive and defines 13 basic qualitative relations
between two intervals: before, meets, overlaps, starts, during, finishes, equals — and their
six inverses (after, met-by, overlapped-by, started-by, contains, finished-by).

A question such as « entre A et B », « avant A », « après A », « depuis A » is a relation
between the interval of the question and the interval of the candidate line. Our reader
keeps this fragment: the window `[du, au]` filtered by inclusion, plus before / after /
since. `starts`, `finishes`, `overlaps` are not used yet.

## 4. Calendar arithmetic (ISO 8601)

- A day is an integer: days since 1970-01-01 (`jour_iso`, `date_iso`). Adding or subtracting
  N days is integer arithmetic and carries months and years: 2026-12-26 − 3 = 2026-12-23;
  2026-01-02 − 3 = 2025-12-30.
- Convention: today = 0, hier = −1, avant-hier = −2, « il y a N jours » = −N. No inclusive
  counting on a date: `[du, au]` has `au − du + 1` days (an inclusive duration: 23 → 26 = 4
  days), but « il y a N jours » is the point at `j − N`.
- Weeks: ISO 8601, Monday first; `la semaine dernière` = [Monday − 7, Sunday − 1] of the
  week before `today`.
- Durations are written `PnYnMnDTnHnMnS` in TIMEX3 values (`P3D` = three days).

## 5. Expression → object → operation

| Expression (FR / EN) | Object | Mathematics | in `temps.rs` |
|---|---|---|---|
| aujourd'hui / today | point | j | `[j, j]` |
| hier / yesterday | point | j − 1 | `[j−1, j−1]` |
| avant-hier / the day before yesterday | point | j − 2 | `[j−2, j−2]` |
| il y a 3 jours / 3 days ago | duration + point | j − 3 | `[j−3, j−3]` |
| a couple of / a few / several + unit ago | approximate duration | 2 / 3 × unit (calendar months) | `[j, j]` |
| il y a 2 mois | duration | date − 2 months, day clamped | `[x, x]` |
| dans 3 jours / in 3 days | point | j + 3 | `[j+3, j+3]` |
| la semaine dernière / last week | interval | ISO week before | `[Mon−7, Sun−1]` |
| le mois dernier / last month | interval | [1st, last day] of previous month | Fenetre |
| en mai 2025 / in May 2025 | interval | [2025-05-01, 2025-05-31] | Fenetre |
| en 2024 / in 2024 | interval | [2024-01-01, 2024-12-31] | Fenetre |
| entre A et B / between A and B | interval | [A, B] | Fenetre |
| du A au B / from A to B | interval | [A, B] | Fenetre |
| depuis A / since A | interval | [A, j] | Fenetre |
| avant A / before A | interval | (−∞, A−1] | Fenetre |
| après A / after A | interval | [A+1, j] | Fenetre |
| lundi dernier / last Friday | point | the previous such weekday (7 days if today is it) | Fenetre |
| vendredi prochain / next Monday | point | the next such weekday (7 days if today is it) | Fenetre |
| la dernière fois / the last time | selection | argmax date among matches | `Quand::Derniere` |
| la première fois / the first time | selection | argmin date among matches | `Quand::Premiere` |

## 6. What the literature shows we still lack

1. **Reference time R (Reichenbach).** `la veille de X`, `le lendemain de X`, `le jour même
   où…` take the date of the event X as reference, not today. Frequent in recall questions.
   **Partly done:** `la veille de X`, `le lendemain de X`, `le jour avant/après X`,
   `the day before/after X` → `Quand::Decalage { delta, base }`; if X is a date the result
   is immediate, otherwise the reader resolves the date of X (BM25) and reads that day.
2. **Sets (TIMEX3 SET).** `tous les lundis`, `chaque mois` are periodic sets, not intervals.
   **Partly done:** weekdays with a quantifier (`tous les lundis`, `chaque mardi`,
   `every Monday`, `en semaine`); no monthly or every-N-days sets yet.
3. **Under-specified dates.** `un vendredi` (which one?), `le 3` (of which month?). SUTime
   uses the verb tense and the surrounding references. `le 3 mai` without a year takes the
   year of `today` — right for a question written now, wrong for an old sentence.
4. **Granularity.** A month is 28–31 days; compare by containment, never through a mid-date.
5. **Time zones.** We count civil dates, not instants: a timestamp 2026-12-26T23:30−05:00 is
   26 Dec locally and 27 Dec in UTC. Facts carry a date (`valide_du`), not an instant.

## 7. Tests as laws

Rather than examples only, the translator can be checked against laws:

- for every day t and N in 0..400: `comprendre("il y a N jours", t)` = date(t) − N;
- idem `dans N jours` = date(t) + N;
- a window is never empty: `du ≤ au`;
- `entre A et B` and `du A au B` give the same interval;
- `la semaine dernière` is exactly 7 days and ends the day before this week's Monday;
- no answer without a `today` argument (already enforced by the signature).

These are cheap to add as a loop in `temps::tests` (no dependency needed).

## 8. Sources

- J. F. Allen (1983), *Maintaining Knowledge about Temporal Intervals*, CACM 26(11):
  https://cse.unl.edu/~choueiry/Documents/Allen-CACM1983.pdf
- A. X. Chang, C. D. Manning (2012), *SUTime: A Library for Recognizing and Normalizing
  Time Expressions*, LREC: https://aclanthology.org/L12-1122.pdf
- J. Pustejovsky et al. (2003), *TimeML*, and TimeML 1.1b specification:
  https://timeml.github.io/site/publications/timeMLdocs/timeml_1.1b.htm
- H. Reichenbach (1947), *Elements of Symbolic Logic*; Stanford Encyclopedia of
  Philosophy, *Tense and Aspect*: https://plato.stanford.edu/entries/tense-aspect/
- ISO 8601:2019 and ISO 8601-2:2019 (dates, durations, weeks):
  https://en.wikipedia.org/wiki/ISO_8601

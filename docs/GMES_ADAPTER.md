# GMES adapter — `anima gmes`

ANIMA speaks the **GMES v1.0** user-space adapter contract
([SPEC.md](https://github.com/gmes-org/GMES/blob/main/SPEC.md) §5,
[ADAPTER_CONTRACT.md](https://github.com/gmes-org/GMES/blob/main/adapters/ADAPTER_CONTRACT.md)):
newline-delimited JSON over stdin/stdout, two physically separate causal stages
(history first, question only after), one fresh process per case.

```bash
cargo build --release
python -m gmes run --cohort runs/phase1.jsonl --track 1B \
  --adapter "/path/to/anima gmes" --name anima-1b --out runs/run_anima
```

## What the adapter does

No model, no network, no disk: everything lives in memory (`crates/anima-core/src/gmes.rs`),
search is `anima_core::lecture::bm25` applied to the turns.

| Message (kernel → adapter) | Reply |
|---|---|
| `{"op":"ingest","track":"1A\|1B\|2","turns":[…]}` | `{"ok":true,"version":"anima-×","ingest_ms":0,"ingest_llm_tokens":0,"ingest_embedding_calls":0,"ingest_usd":0}` |
| `{"op":"ingest_batch",…}` / `{"op":"ingest_done",…}` | same (streaming ingest supported) |
| `{"op":"query","question":"…","max_items":10,"max_bytes":16000}` (track 1A) | `ranked_turn_ids`: at most `max_items` unique canonical turn ids, best first |
| `{"op":"query",…}` (track 1B) | `items`: `{text, session, date, kind}`, BM25 best first then recent turns, under `max_bytes` **counting the `[session \| date \| kind] ` header and trailing newline** |
| `{"op":"list_tools"}` | 3 read-only tools: `search` (`query`, `limit`), `timeline`, `read_session` (`session`, `limit`, `offset`) |
| `{"op":"tool_call","tool":"…","arguments":{…}}` | `items` (same shape) |
| `{"op":"close"}` | the process exits 0 |

A question with no term in common with the history returns the most recent turns rather than
nothing (1A: `max_items` last turns; 1B: the recent turns fill the remaining byte budget).

## What was run against the reference runner

Reference runner cloned from `gmes-org/GMES` (Python 3.14, no pip install), 27 Dec 2026:

| Cohort | Track | Cases | transport_error | budget_violation | tool_violation | timeout |
|---|---|---:|---:|---:|---:|---:|
| `smoke-v1` (synthetic fixture, N=8) | 1A | 8 | 0 | 0 | 0 | 0 |
| `smoke-v1` | 1B | 8 | 0 | 0 | 0 | 0 |
| `lme50` (LongMemEval-S export, N=50, 2 `_abs`) | 1A | 50 | 0 | 0 | 0 | 0 |
| `lme50` | 1B | 50 | 0 | 0 | 0 | 0 |
| `lme50` | 2 (deterministic probe) | 50 | 0 | 0 | 0 | 0 |

Each run: ~3.7 s for 50 cases (ingest + query of a full LongMemEval-S haystack per case,
single process, no model). Dispositions are `pending_grade` — **no answer score is claimed**:
grading needs a cohort-locked reader, which is a paid run and was not done.

For the offline smoke pipeline the two reads (ANIMA 1B vs the `bm25_packer_track1b.py`
baseline, `--backend mock`) pass through `gmes blind` (8-item blind packet).

## Byte budget — `anima contexte --max-bytes N`

`contexte` (and `contexte --large`) accept `--max-bytes N`: the header and the protocol are
kept, fact lines are added in their reading order until the budget, and the `TOTAL:` line is
recounted (`TOTAL: k (tronqué à N octets)`). UTF-8-safe cut, one TOTAL line only. Unit test
`tronquer_bytes_respecte_le_plafond_et_recompte_total`.

On the real vault a question's context is ~6,200 octets (18 lines) — already under the GMES
1B 16,000-byte ceiling; `--max-bytes 1500` keeps 4 lines in 1,288 octets. The
score-vs-bytes curve still needs a reader (paid).

## Not done yet (card #53)

- A real reader run (`gmes read --backend …`) and blind grading — paid.
- Track 2 with `--reader-backend` (interactive turns): only the deterministic probe passes.
- The score-vs-bytes curve inside the 16,000-byte ceiling.

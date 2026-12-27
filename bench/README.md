# Bench — the research scripts and logs

Everything that produced the numbers in the README and in `docs/RESEARCH.md`.

## Layout

- `scripts/` — the Python bench scripts (191 files, from the first probe to `bench_v68_core_obs.py`).
  They expect the public LongMemEval-S dataset (`longmemeval_s_cleaned.json`) in the same folder;
  it is not committed here (265 MB) — download it from the LongMemEval release.
  Machine-specific paths are replaced by `$HOME`.
- `logs/` — the per-question results of the core measurements:
  - `logs_core_v62.jsonl` — core path, raw registry, 139/500 (27.8 %)
  - `logs_core_v64.jsonl` — `anima contexte --large`, 370/500 (74.0 %)
  - `logs_core_v65.jsonl` — + OBSERVATIONS block, 399/500 (79.8 %)
  - `logs_core_v68.jsonl` — + clean ingestion and `--today`, **420/500 (84.0 %)**
  - `occ_v68.jsonl` — the occurrence sets extracted by the v63 ingestion (69.6 per question).

Each log line: `qi`, `type`, `question`, `gold`, `ans`, `j` (judge verdict), `juge_brut`, `ctx_len`.

## Own vault

`cargo run --release -p anima-bench -- vault <folder>`: extract → rebuild (throw-away home) → measure (recall@k), no key. See `docs/BENCH_VAULT.md`.

# Journal exchange format — `anima-journal` v1

> **Status: frozen.** 27 Dec 2026, for v1.0. These fields, the hash rule and the chain checks
> are the contract: a change that breaks an older file is a `version: 2`, never an edit.
> `crates/anima-core/tests/golden_journal_v1.rs` re-verifies a frozen export on every test run.

A single JSON file that carries the whole journal of an ANIMA home. Written by
`anima export --format journal --out file.json`, checked by `anima verify <file>`, and
restored into an empty home by `anima import journal <file>`. The aim is a format other
tools can read or produce: it holds every event, its chain and its refs, nothing else.

## Envelope

```json
{
  "format": "anima-journal",
  "version": 1,
  "exported_at": "2026-12-27T10:00:00+01:00",
  "count": 12,
  "head": "<hash of the last event>",
  "events": [ { … }, { … } ]
}
```

- `format` — always `anima-journal`.
- `version` — `1`; a reader must refuse a version it does not know.
- `exported_at` — RFC 3339, informational.
- `count` — number of events.
- `head` — the `hash` of the last event (`""` for an empty journal).
- `events` — the events, in sequence order.

A bare array of events (or one JSON event per line, as in `journal.jsonl`) is accepted
by `verify` and `import journal` as well; the envelope is what `export` writes.

## Event

| field    | type    | meaning |
|----------|---------|---------|
| `ref`    | string  | immutable reference `TYPE-XXXXXXXX` — `F-` fact, `E-` event, `N-` entity, 8 Crockford base32 chars (no I, L, O, U) |
| `seq`    | integer | 1, 2, 3 … — continuous, one per event |
| `ts`     | string  | RFC 3339 local time of the write |
| `kind`   | string  | event kind (`fait_cree`, `fait_supplante`, `occurrence_cree`, `lien_cree`, `retracte`, `conteste`, …) |
| `acteur` | string  | `A-1` human, `A-2` main agent, `A-3` sub-agent, `A-4` cron — the actor that wrote it |
| `objet`  | string? | the reference the event acts upon (omitted when absent) |
| `source` | any?    | provenance, free JSON (omitted when absent) |
| `sujet`  | string? | subject label (omitted when absent) |
| `payload`| any     | event body — free JSON, per kind |
| `prev`   | string  | the `hash` of the previous event (`""` for seq 1) |
| `hash`   | string  | SHA-256, lowercase hex, of the canonical JSON below |

## Hash

`hash` = SHA-256 (lowercase hex) of the UTF-8 JSON **object** that holds exactly these
ten keys — `ref`, `seq`, `ts`, `kind`, `acteur`, `objet`, `source`, `sujet`, `payload`,
`prev` — with absent optional fields written as `null`, and keys in the encoder's map
order (sorted: `serde_json`'s default). No whitespace besides what the encoder emits
(`serde_json::to_string`). The `hash` field itself is not part of the hashed object.

## Chain

`verify` (and `import journal`, before writing anything) checks, for every event:

1. `seq` is `index + 1` (starts at 1, no gap);
2. `prev` equals the previous event's `hash` (`""` for the first);
3. the recomputed `hash` equals the stored `hash`;
4. `ref` is unique.

A single changed byte in a payload breaks the hash — the chain is the integrity proof,
it is not a signature.

## Import

`anima import journal <file>` writes the events into an **empty** home (a non-empty
journal is refused: merging two chains is not this format's job), then re-verifies the
written chain. Nothing is merged, nothing is rewritten: the events keep their `seq`,
`ts` and `hash`.

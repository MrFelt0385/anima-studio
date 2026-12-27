# ANIMA Studio SDKs

Thin clients: they shell out to the local `anima` binary. No network, no dependency, no
protocol to invent — the same five calls in Python and TypeScript.

## Python

```bash
pip install -e sdk/python
```

```python
from anima_studio import Anima
a = Anima(vault="~/vault/Hermes/Memory")   # or set ANIMA_BIN / ANIMA_VAULT
print(a.wake())
print(a.context("when did I move to Bordeaux?"))
a.fact_new("trajets", "Je prends le train de nuit pour Rome.", source="s:chat")
print(a.why("F-XXXX"))
print(a.sante())
```

| call | what it does |
|---|---|
| `wake(budget=500)` | the wake packet: active topics, recent facts, time marks |
| `context(question, k=None)` | the dated reading context for one question |
| `fact_new(sujet, texte, preuve=None, source=None, remplace=None)` | write a dated fact in the journal |
| `why(ref)` | proof level, date, chain — why ANIMA believes this |
| `sante()` | memory health: orphans, contested facts, deadlines |
| `search(q)`, `dossier(sujet)`, `sujets()` | shortcuts; `run(*args)` for anything else |

Errors raise `AnimaError` with the binary's stderr.

## TypeScript / JavaScript

```bash
npm install ./sdk/typescript
```

```ts
import { Anima } from "anima-studio";
const a = new Anima({ vault: "~/vault/Hermes/Memory" });
console.log(a.wake());
console.log(a.context("when did I move to Bordeaux?"));
a.factNew("trajets", "Je prends le train de nuit pour Rome.", { source: "s:chat" });
```

Same calls, camelCase (`factNew`), synchronous (`spawnSync`), errors as `AnimaError`.

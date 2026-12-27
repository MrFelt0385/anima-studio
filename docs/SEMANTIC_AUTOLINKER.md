# Semantic Auto-Linker (Obsidian) — what it gave us (27 Dec 2026)

Source: post @yousifADK, 27 Dec 2026 — https://x.com/yousifADK/status/2137004677220692011 →
write-up https://yousifaldakoki.com/blog/obsidian-semantic-auto-linker-large-vault-performance →
code quality notes https://github.com/ysf-ad/semantic-auto-linker/blob/1.1.2/docs/retrieval-quality.md
(Obsidian plugin, 4 000+ downloads, v1.1.2).

**What it is.** An Obsidian plugin that *suggests* links between notes: keyword search
(BM25) and embedding search fused by **reciprocal rank fusion** (two scores of different
nature cannot be added directly), overlapping passages with the note title attached, a
local cross-encoder reranker (ms-marco-MiniLM) that requires the link text and its
context to sit in the same passage, and a 2D/3D semantic map of the vault. Every
suggestion is reviewed by the human before any link is written.

## What we take

1. **Semantic link candidates in the dream** (`anima reve`). The dream only proposes
   quasi-duplicates by lexical overlap (60 % of content words); two facts saying the same
   thing in different words escape it. An embedding pass proposing *candidate* links
   (never applied alone) fills that hole. It is the only place where embeddings look
   useful for us — for retrieval BM25+dense is already measured and dead (E1-5).
   *Card opened: #47.*
2. **Entity disambiguation.** Their fixes map onto our `entites.rs`: a title/alias that
   belongs to more than one note must not resolve (we take the first match); initials
   alone do not make an acronym; a title-cased word is not a first name.
3. **The reranker that rejects the right answer.** Their cross-encoder ranked the correct
   explanation first, then rejected it on a zero-logit cutoff. Lesson for #35: no hard
   cutoff, measure the recall of the threshold.
4. **Overlapping passages with the title attached** — for long content; our FTS index
   keeps 4-grams, not passage chunks.
5. **Performance recipes for #38 / an explorer**: whole-vault PCA with cached coordinates
   (otherwise points move whenever the scale changes), power iteration instead of a full
   SVD (19.45 s → 368 ms on 10 000 notes), kNN keeping the k smallest distances without
   sorting (19.79 s → 285 ms, same 18 960 edges), lazy index build.

## What we do not take

- The plugin itself: TypeScript/Node + ONNX WASM in Obsidian, not an API our Rust engine
  can call.
- Hybrid BM25+embeddings for retrieval — already tested and rejected (E1-5: recall gains
  do not convert).
- A « calibrated » cosine threshold — they state themselves it is not calibrated.
- Untyped wikilinks as fact links: ours are typed and signed by an actor.

## Via Obsidian, concretely

Installing it in the Hermes/Memory vault would suggest links between the topic notes —
comfort for the user, not for the engine (its links are untyped wikilinks).

## What it says about our position

Their problems (ambiguous names, retrieval from long notes, honest evaluation of a
reranker's cutoff, human review before writing) are the ones we met in the engine: refs
and actors instead of titles, typed links instead of wikilinks, `anima why` instead of a
graph edge. The one missing piece on our side is exactly item 1: links proposed by
meaning, not by spelling.

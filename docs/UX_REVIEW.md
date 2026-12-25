# ANIMA Studio — UI/UX review (25/12/2026)

Scope: the Tauri 2 front (`apps/studio/ui/index.html`, plain HTML/CSS/JS) as shipped in
v0.1.0-alpha.3, its 7 views, the snapshot contract and the write flows.
Method: walkthrough of the running app, reading of the markup/styles, and a headless render
of the same page (`python3 -m http.server` + Playwright) to check computed styles.

## P0 — the bug that emptied Préférences (fixed, `a56196f`)

Tauri 2 only exposes `window.__TAURI__` when `app.withGlobalTauri` is true in
`tauri.conf.json`. Without it:

- `EN_TAURI` was false inside the real app, so the page loaded `snapshot.json` (a stale file)
  instead of invoking the Rust snapshot;
- `document.body.classList.add("sans-ecriture")` hid **every `.panneau`** (CSS rule
  `.sans-ecriture .panneau{display:none}`), which is why the Préférences view showed only its
  title and subtitle;
- every write action was hidden too.

Fixed: `app.withGlobalTauri: true`; workspace version bumped to `0.1.0-alpha.3` (the footer
now reads `v0.1.0-alpha.3 · 47 faits`). Rule: a UI mode switch that depends on a runtime
global must fail **open** in the packaged app, never hide content silently.

## What already works

- 7 numbered entries in the rail, clear selected state (`aria-current` + accent), keyboard
  arrows left/right.
- Cream paper palette, serif titles, mono refs: consistent identity.
- The wake packet is shown verbatim with a token gauge (670 / 700) — honest.
- A read-only fallback (`snapshot.json`) exists for preview.

## P1 — trust and safety

1. **Destructive actions without confirmation.** *Écarter* / *Dormir* ran on one click.
   → confirm dialogs added; result is still written to the journal.
2. **No loading state.** The snapshot took 5.9 s in the last run (47 facts, 63 events) and
   the window showed nothing meanwhile. → skeleton or "chargement …" and keep the measured
   `gen_ms` visible.
3. **Errors are nearly invisible.** A snapshot failure only writes into the rail's journal
   line. → an error banner on the active view.
4. **The MCP LED is file-based.** Green means "declared in a client config", not "the server
   answers". → label it "déclaré dans …" and offer a "tester" button later.

## P2 — clarity and daily use

- **Filtering only exists on Faits.** Chronologie (63 lines) has no filter by kind/topic;
  Sujets/Acteurs/Échéances are plain tables — add a small filter row per view.
- **Rendering cost.** `rendreFaits()` rebuilds the whole list on every keystroke; fine at 47
  facts, not at 500. → debounce the input and virtualise or paginate.
- **Réveil refs are not clickable.** The list of `F-…` at the right of the gauge should open
  the fact sheet.
- **Default proof level "établi"** in the new-fact form is the strongest; default should be
  "rapporté" so the author consciously upgrades.
- **i18n leaks.** Rail footer strings ("événement(s), chaîne valide", "faits") are hard-coded
  in French.
- **Accessibility.** The LED is colour-only (add text: already next to it, good), focus-visible
  styles are absent on most controls, and `--encre-3` on `--papier` at 11.5 px is borderline
  AA. → add `:focus-visible` outline and bump the small text size to 12 px.
- **Narrow windows.** Rail is a fixed 238 px; below 900 px it squeezes the fact columns.

## P3 — polish

- The app icon (manga avatar) does not match the S + diamond + leaves logo used elsewhere.
- The chrono text column can contain very long payloads: clamp to 3 lines with expand.
- The footer date (`2026-12-22` in the old snapshot) is the snapshot date, not the real date:
  label it "snapshot du …".

## Prioritised plan

1. **Now (done)**: `withGlobalTauri`, version bump, confirmation dialogs.
2. **Next**: loading skeleton + error banner; clickable refs in Réveil; i18n for footer
   strings; focus-visible.
3. **Then**: per-view filter rows; new-fact default "rapporté"; Réveil → fact sheet links.
4. **Later**: MCP "tester" probe; undo affordance; onboarding empty state.

## Anti-goals

- No chat assistant embedded: the app is a ledger viewer, not a chatbot.
- Do not hide the journal: refs, dates and proofs stay visible.

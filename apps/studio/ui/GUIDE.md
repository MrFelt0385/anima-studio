# ANIMA Studio — front-end guide

Everything a contributor needs to work on the interface: where it lives, what is already
there to reuse, what is still open, and the rules not to break. This file lives on the
`front` branch — the working branch for UI work.

## 1. Where things are

- `apps/studio/ui/index.html` — the **whole front**: HTML + CSS + JS in one file, no build
  step, no framework, no CDN, no external font (it must work offline).
- `apps/studio/ui/snapshot-exemple.json` — a fictional snapshot (2 facts, 4 events) to
  work in a plain browser. Copy it to `snapshot.json` (the ignore list keeps any
  `snapshot.json` out of git, so your real journal never gets committed).
- `apps/studio/ui/snapshot.json` — the real snapshot of your own `~/.anima`, written by
  the app; ignored by git, never committed.
- `apps/studio/src-tauri/src/main.rs` — the Tauri commands the front can call.
- `anima-studio --dump` — prints the exact JSON the UI consumes (the snapshot contract).
- `docs/UX_REVIEW.md` — the UI review and priorities (P1 → P3).
- `docs/EVOLUTIONS.md` — the open ideas, with what stands in the way.

## 2. Preview it without compiling anything

```sh
cd apps/studio/ui
cp snapshot-exemple.json snapshot.json   # fictional data; snapshot.json is git-ignored
python3 -m http.server 8766 --bind 127.0.0.1
# open http://127.0.0.1:8766/index.html — preview mode: write actions hidden
```

Without a `snapshot.json` the page says « ni Tauri ni snapshot » (no Tauri, no snapshot):
in a browser that is the expected message when the file is missing. To use your own
data instead, run `anima-studio --dump > snapshot.json` (real data — it stays local).

## 3. The 12 views (left rail)

| # | view id | FR | EN |
|---|---|---|---|
| 01 | `reveil` | Réveil | Wake |
| 02 | `faits` | Faits | Facts |
| 03 | `sujets` | Sujets | Topics |
| 04 | `chrono` | Chronologie | Timeline |
| 05 | `acteurs` | Acteurs | Actors |
| 06 | `echeances` | Échéances | Deadlines |
| 07 | `preferences` | Préférences | Preferences |
| 08 | `contexte` | Contexte | Context |
| 09 | `carte` | Carte | Map |
| 10 | `graphe` | Graphe | Graph |
| 11 | `sante` | Santé | Health |
| 12 | `cal` | Calendrier | Calendar |

`←` / `→` switch views — only when focus is **not** in an input, textarea, select or
contenteditable (fixed in `acbce06`).

## 4. What already exists (build on it, don't redo it)

- **i18n**: `const I18N = { fr: {...}, en: {...} }`, `t(key)`, static text carries
  `data-i18n="key"`. Language is `localStorage["anima.lang"]` and the `prefs` command.
  Every new string goes in both dictionaries.
- **Design tokens** (`:root` CSS variables): `--papier`, `--papier-2`, `--carte`,
  `--encre`, `--encre-2`, `--encre-3`, `--filet`, `--filet-fort`, `--accent`, `--accent-doux`,
  `--vert`, `--rouge`, `--jaune`, `--ardoise`, `--serif`, `--sans`, `--mono`, `--r`, `--r-s`,
  `--ombre`, `--sortie`. Identity « Registre »: warm paper, serif titles, monospaced refs.
- **Classes to reuse**: `.barre` (filter bar), `.champ`, `.petit`, `.btn`, `.puce`,
  `.vide` (empty state), `.compte`, `.chrono-ligne` (with `.sq`, `.ts`, `.kd`, `.tx`),
  `.ligne-fait`, `.mini-liste`, `:focus-visible` outline is already global.
- **Actions** (Tauri only, hidden in preview): `creer_fait`, `ecarter_fait`,
  `dormir_fait`, `ajouter_preuve`; reading: `snapshot`, `prefs`, `ecrire_prefs`,
  `contexte_large`, `ingestion_a_faire`, `journal_verify`.
  Writes go **through the journal** via Tauri commands — never bypass them.
- **Chronologie**: narrow-window layout (PR #2, `<=700px`), type filter with translated
  label + raw code in small (PR #3): `<select id="type-chrono">`, `#chrono-tout`,
  `#chrono-vide`, `libType(code)`, `rendreChrono()`.
- **Faits**: search box `#q-faits` and proof-status filter.
- **Contexte**: ask the engine a dated context, ingestion queue (`--a-faire`).
- **Santé** (#12): the health view reads `SNAP.sante` (`anima_core::sante::rapport(...).to_json(30, &journal_msg)`) and `SNAP.ordonnances` (`docteur::diagnostiquer(...).iter().map(to_json)`). Big indice, the dimensions (vives / suppl. / écartées / dormantes / sujets / chaînes / faits), one block per non-empty list (orphelins, contestés, périmés, sans source, doublons, échéances dépassées, sujets sans activité, sujets sans fait) and the doctor's prescriptions (soin: fusionner / ecarter / à la main). Read-only for now: `--appliquer` stays CLI.
- **Calendrier** (#19): month grid from `SNAP.calendrier` (list of touched days: `date`, `j`, `faits`, `occurrences`, `sujets`; filled from `anima_core::calendrier::Calendrier::depuis(&evs)` in `snapshot_value()`). Days with something are lit with their count; `←` / `→` move by month, `Ce mois` resets. Click a lit day → the Chronologie, filtered on that day (events whose `ts`, `payload.valide_du` or `payload.le` match); the chip `AAAA-MM-JJ ✕` clears the filter.
- **Graphe** (#38): a fact at the centre, its **typed links** (`SNAP.liens`, relation written on
  the edge, e.g. `remplace`), its **entities** (`SNAP.entites`, diamonds; the entity's facts
  are listed below on click) and its **sources** (`SNAP.faits[].source`, rounded rectangles).
  The fiche's button « Écrire un fait » jumps to Faits with the Nouveau fait panel opened on that topic (write-only when Tauri is there; hidden in preview).
  Plain `<svg>`, no dependency: pan by drag, wheel zoom (0.4–4×), `Recentrer` resets. Click a
  fact node to recentre on it; the select/search pick the centre. The snapshot now carries
  `liens` (from `anima_core::liens::from_events`) and `entites` (`anima_core::entites::from_events`).

- **Carte** (#55): a 3D sphere of the topics on a plain `<canvas>` (2D projection, no
  dependency). Radius = age (recent at the surface, old sédimente in the centre), size =
  number of facts, colour = status, ring = a deadline within 21 days. Angles come from a
  small sphere layout (repulsion + attraction along parent/child and same-day facts).
  Drag = rotate, wheel = zoom, hover = title + last fact, click = the topic's brief,
  `Lecture` = grows from the centre outward, oldest first. Read-only: the map only shows
  `SNAP.sujets` and `SNAP.faits`.
- **Préférences**: language FR/EN, wake budget.
- **Responsive**: breakpoints at `1100px` (rail) and `700px` (Chronologie).
- `prefers-reduced-motion` respected.

## 5. What is done / what is open

**Done**: 12 views (incl. the Carte sphere #55, the Graph #38, Santé #12 and the Calendar #19), FR/EN, preferences, write actions, Chronologie responsive + type filter
with empty states, Faits search + proof filter, Contexte (dated context + ingestion queue),
arrow-key guard.

**Open ideas** (see `docs/UX_REVIEW.md`, `docs/EVOLUTIONS.md`, issue #1):

- filters on **Sujets**, **Acteurs**, **Échéances** (the Chronologie filter is the model);
- **loading state** (the snapshot can take a few seconds) and **error state**;

- **accessibility** pass: focus order, contrast, keyboard-only walk-through FR/EN;
- **responsive / narrow windows** on the other views;
- **interactive ledger timeline**: supersession graph (the Chrono view lists events, no graph);
- **choose the judge** (local model or cloud provider) from the app — idea noted by the
  maintainer, not designed yet.


## 6. Rules (do not break)

- **One HTML file**, no framework, no bundler, no CDN, no external font — offline first.
- **French and English** for every string (`I18N`), no hard-coded text.
- **No telemetry.**
- **Writes only through Tauri commands** — never touch the journal directly.
- **Show the data exactly as the engine gives it** — never "fix" or rewrite it in the UI.
- Keep the « Registre » identity (warm paper, serif, monospaced refs).
- In a PR, say what you tested and what you did not (browser, width in px, FR/EN, Tauri or not).

## 7. Working here

- The front has its own branch: **`front`**. Open pull requests against `front`
  (fork → branch → PR), except a one-line fix which can go to `main`.
- From an up-to-date `front`: `sh scripts/branche.sh feat/<subject>`.
- When a batch is tested, `front` is merged into `main` (the released branch).
- Add your name to the **Contributors** section of the README in the same PR.

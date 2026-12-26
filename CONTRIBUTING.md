# Contributing

ANIMA Studio is a volunteer, free and open-source project (MIT). Any help is
welcome — code, documentation, testing, ideas, bug reports.

## How we work — branches

`main` is the stable branch. It should always build and pass the tests, and it
is what gets released. Everything else is a short-lived branch, one topic per
branch.

- Branch from an up-to-date `main`, with a name that says what it does:
  - `feat/<subject>` — a new feature (e.g. `feat/chrono-type-filter`)
  - `fix/<subject>` — a bug fix
  - `docs/<subject>` — documentation only
  - `chore/<subject>` — build, CI, housekeeping
- Keep a branch as short as its topic. Merge it into `main` when it is ready
  and reviewed, then delete it. A branch that stalls can be dropped without
  leaving anything behind on `main`.
- Small things — a typo, a one-line fix — can go straight to `main`.
- Come back to `main` before starting the next topic.
- The Studio interface is a single page (`apps/studio/ui/index.html`): avoid
  running two branches that touch it at the same time, they will conflict.

`sh scripts/branche.sh feat/chrono-type-filter` prepares a fresh branch from
an up-to-date `main` (it refuses to run if your working copy is dirty).

## Interface work — the `front` branch

The Studio interface has its own working branch: **`front`**. Open your UI pull
request against `front` (fork → branch → PR), not against `main`. `front` carries
`apps/studio/ui/GUIDE.md`: the 8 views, the reusable CSS classes and tokens, the
Tauri commands, the identity rules, and the ideas still open — everything needed
to work without reading the rest of the code. When a batch has been tested,
`front` is merged into `main`.

## If you don't have write access

Fork the repository, create a branch in your fork from `main`, and open a Pull
Request against `main` — that's how PR #2 arrived. Say in the description what
changed and why; for a UI change, a screenshot before/after helps a lot.

If you are unsure how to start, open an issue or ask on the issue you are
joining. Nobody here is expected to know the front-end.

## Commit messages

Conventional style, short, in English: `fix(ui): …`, `feat(cli): …`,
`docs(readme): …`, `ci(release): …`. Credit a contributor when the work is
theirs — they stay the author of the commit, and the PR links to them.

## Licence

By contributing you agree that your contribution is released under the MIT
licence of this repository (see `LICENSE`).

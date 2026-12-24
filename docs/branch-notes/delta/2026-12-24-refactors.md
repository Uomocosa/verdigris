## 2026-12-24 (refactors: a folder of noticed cleanups, and its AGENTS.md rule)

### Agreed with the user

- A `docs/refactors/` folder with one file per cleanup noticed but not done, and a "Refactor candidates" section in `AGENTS.md`. Nothing is refactored: each file waits for the user's yes.

### Changed

- `AGENTS.md`: new section "Refactor candidates" after "Code style". The entry format is in a fenced block, so its `# <title>` line does not become a heading of AGENTS.md.
- `docs/refactors/`: 13 files, one per seeded cleanup from the milestone reviews m1, m2 and m3 (`report-review-m1.md`, `-m2.md`, `-m3.md`). The list and the checks against HEAD are in `report-refactors-details.md`.

### Touched outside the home area

- `AGENTS.md` (one section, text only).

### Heads-up for other branches

- None. No code, no API change. The refactor candidates are not done.

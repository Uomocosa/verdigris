## 2026-12-28 (followup: record the 608.2g placement decision)

### Agreed with the user

- The shared `put_rest_after_cast` system moves to a 608.2g rule file, not now.

### Changed

- `docs/refactors/put-rest-after-cast-placement.md`: retitled to that move, added the
  2026-12-28 decision line, and made the single 608.2g rule-file option the `After:`.
  No code moved.

### Touched outside the home area

- None. Docs only.

### Heads-up for other branches

- When the move happens, the verdigris-linter-rules skill should then say where a
  system shared by two rules goes.

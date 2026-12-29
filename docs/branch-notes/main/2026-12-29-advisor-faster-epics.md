## 2026-12-29 (advisor: faster epics, branch `main`)

### Agreed with the user

- After milestone 1 of the refactors-and-bugs epic: all work moves from the branch `delta` to `main`, and the shared folder
  `verdigris-delta/` becomes `verdigris/`.
- The commit hooks run one command after the other; each shows all its errors, and after one that fails the next don't start.
- Workers compile with `just clippy` instead of `cargo check`. Trial: at most three clippy runs at once on this PC.
- Build folders are a permanent pool, `~/.cache/cargo-target/verdigris-build-<n>`; only the user has them deleted.

### Changed

- `prek.toml`: `fail_fast`, and `lint` and `clippy` have their own priorities (order: fmt, lint, clippy).
- `justfile`: `fmt` runs both formatters and `lint` every crate before they fail; `lint` calls the built linter directly
  (4 s instead of 7 s, 38 lines of output instead of 278); `clippy` takes one of three locks in `/tmp`.
- `AGENTS.md`, `docs/WORKFLOW.md`, and the skills `land`, `delta-repo-notes` and `propose-next-keywords` say the same.

### Touched outside the home area

- `justfile`, `prek.toml`.

### Heads-up for other branches

- `delta` on GitHub stays where it is until the user's other PCs have switched to `main`. Nothing is pushed to it any more.
- The shared folder was moved: in the Delta app, "Existing Local Checkout" > "Locate..." must point to the new folder, else a worker's remote `local` is Delta's own archive and nothing lands.

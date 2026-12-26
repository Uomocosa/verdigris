---
name: delta-repo-notes
description: verdigris specifics for the global delta-orchestrator skill - integration branch, full suite, brief rules (CR quotes, code placement), build notes. Read by every Delta orchestrator before its first brief.
disable-model-invocation: true
---

# verdigris notes for delta-orchestrator

- Shared folder: `/home/uomocosa/Syncthing/[R] Rust/verdigris-delta`; integration branch `delta` (later `main`); push clone:
  `/home/uomocosa/Syncthing/[R] Rust/verdigris-push` (`land`).
- Build dir per job: `CARGO_TARGET_DIR=~/.cache/cargo-target/verdigris-<epic>-<job>`, seeded from `verdigris-push`. Never let two
  copies share one: Cargo then takes the other copy's build for its own and the tests check the wrong code (2026-12-20). `Cargo.lock` is tracked: without it nothing builds (verdigris + leyline pin the yanked `serde =1.0.229`).
- Pin released tags in the committed `Cargo.toml` (Delta skips the `lele-pins` filter).
- Workers iterate as in AGENTS.md "How to iterate" (start, check only, conclude); a brief names the section and doesn't copy it. Test builds queue, one at a
  time on the PC, so a quiet worker may be waiting for another one's build.
- Checks before every hand-back (after solving conflicts: `delta-worker` "After a refresh"): `just fmt`, `just clippy`, `just lint`, `just test` (the last one
  catches system counts, keyword_samples, CREATURE_TYPES). `just test` gets a time limit of one hour (3600): the queue
  counts too, and two runs were killed just before their end (2026-12-22). Not repeated after the merge into the shared folder: the advisor runs the suite once per milestone.
- `merge.env` (`delta-orchestrator` §4):
  ```bash
  export PATH="/home/uomocosa/Syncthing/[R] Rust/bin:$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
  FORMAT='cargo fmt --all'
  CHECK='cargo check --workspace --all-targets --all-features'
  PROTECTED=':(glob)**/Cargo.toml :(glob)**/lele.toml justfile prek.toml'
  SOURCES='\.(rs|toml|dl)$'
  BUILD_DIR="$HOME/.cache/cargo-target/verdigris-<epic>-"
  UNIT=<epic> MODEL=<model-roster> MEMORY=6G
  SEED="$HOME/.cache/cargo-target/verdigris-push"
  PUSH="/home/uomocosa/Syncthing/[R] Rust/verdigris-push"
  ```
- Hooks in a new shared folder or push clone: `just setup`.
- Every build prints `allow-unwrap-in-tests` manifest errors from the linter's test crates: harmless. The engine's package is
  `verdigris-rule-engine` (`just tp verdigris-rule-engine <pattern>`). Copy this line into `worker-env.md`.
- A filter that ends in "0 tests run" exits 0: treat it as a failure (wrong name, or a build of other code).
- One job = one mechanism, one keyword or one fix.
- Files a brief names to read in full (`delta-orchestrator` §5), by kind of job:
  | Job | Read in full |
  |---|---|
  | keyword or card text | `verdigris-vocabulary`, SMELLS of `verdigris-style` |
  | rule engine | `verdigris-rules-style`, SMELLS of `lele-syntax-rs` |
  | both | all four |
  RATIONALE and `CHANGEABLE_RULES.md` only where one of these points to them. `worker-env.md` copied from an earlier epic: remove its own reading list.
- **Sources for every keyword or rule job** (plan, edit and review): follow `verdigris-vocabulary` §3 step 1, rules document and
  online rulings. The report lists each source (CR number, or link and date), the sentence that decides, and the test that
  proves it. No ruling found: it says where the worker looked.
- **Correctness is the goal** for the job's own card, keyword or rule in ordinary play. A rarer case that is still wrong is recorded, never silent, and costs no round: AGENTS.md rule 12.
- CR rules quoted by the orchestrator from `docs/MagicCompRules-20250919.txt`; "no CR citation that isn't copied from there";
  `python3 scripts/check-quotes.py docs/MagicCompRules-20250919.txt <files>` prints `mismatches: 0` before hand-back.
- Code goes in the owning rule file; shared helpers for rule files in a normal `mtds/` module (VRDG002 allows one
  pub fn per rule file).
- The worker's report has a **rule table**: one row per sentence of every quoted CR rule, with the `file:line` that
  implements it and the test that proves it, or "not covered" and why. The advisor rebuilds the table from the milestone's diff
  and the CR alone, then compares. "Not covered" in a rare case is a known bug, not a reason for a round. Pay attention to WHEN something happens: triggered or immediate, uses the stack, layer
  order, "at the time". (2026-12-18: layer order, the speed trigger and Mayhem's discard condition were all wrong
  while the suite was green and the reports silent.)
- **Test cards**: the report shows each new or changed test card's Scryfall text next to its definition, line by line. A difference
  is an unmet goal (AGENTS.md rule 9). Twice on 2026-12-21 a card was merged-ready with a changed target or number.
- CR text: `grep` the rule number in `docs/MagicCompRules-20250919.txt`.
- Keep structured `bevy::log` lines.
- Evidence: `.local-run/orchestrator/2026-12-17-delta-stress/` (`delta-report.md`, `run-k1-k3.md`).
- Before hand-back the worker runs `just test` once (full fast suite), except after a refresh with only list conflicts
  (`delta-worker` "After a refresh"): post-merge reds so far were
  repo-wide tests (system counts, non-exhaustive `match`, `use` blocks) that filtered runs miss.

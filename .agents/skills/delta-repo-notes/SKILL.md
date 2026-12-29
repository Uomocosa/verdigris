---
name: delta-repo-notes
description: verdigris specifics for the global delta-orchestrator skill - integration branch, full suite, brief rules (CR quotes, code placement), build notes. Read by every Delta orchestrator before its first brief.
disable-model-invocation: true
---

# verdigris notes for delta-orchestrator

- Shared folder: `/home/uomocosa/Syncthing/[R] Rust/verdigris`; integration branch `main`; push clone:
  `/home/uomocosa/Syncthing/[R] Rust/verdigris-push` (`land`).
- **Standing worker rules**: `references/worker-env.md`. Every edit brief tells the worker to read it first (absolute path, in the shared folder); don't copy it.
- Work dir: workers get `~/.local/share/delta-orch/<epic>`, a link to the real one, because `[R] Rust` in a path breaks some tools.
- A build folder starts at 3 GB (dependencies only, 40 s on a quiet PC) and grows to 15-20 GB with use.
- Build folders: `~/.cache/cargo-target/verdigris-build-<n>`, shared by all epics and kept until the user says to delete them. `worker` gives each job a free one, or makes one more from `verdigris-push`. Never let two
  copies share one: Cargo then takes the other copy's build for its own and the tests check the wrong code (2026-12-20). `Cargo.lock` is tracked: without it nothing builds (verdigris + leyline pin the yanked `serde =1.0.229`).
- Pin released tags in the committed `Cargo.toml` (Delta skips the `lele-pins` filter).
- The test job gives `just test` a time limit of one hour (3600): the queue counts too, and two runs were killed just before their end (2026-12-22).
- `merge.env` (`delta-orchestrator` §4): copy it from here, not from another epic:
  ```bash
  export PATH="/home/uomocosa/Syncthing/[R] Rust/bin:$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
  BUILD_DIR="$HOME/.cache/cargo-target/verdigris-build-"
  UNIT=<epic> MODEL=<model-roster> MEMORY=8G
  SEED="$HOME/.cache/cargo-target/verdigris-push"
  PUSH="/home/uomocosa/Syncthing/[R] Rust/verdigris-push"
  ```
- Hooks in a new shared folder or push clone: `just setup`.
- One task = one mechanism, one keyword or one fix.
- Files a brief names to read in full (`delta-orchestrator` §5), by kind of job:
  | Job | Read in full |
  |---|---|
  | keyword or card text | `verdigris-vocabulary`, SMELLS of `verdigris-style` |
  | rule engine | `verdigris-rules-style`, SMELLS of `lele-syntax-rs` |
  | both | all four |
  RATIONALE and `CHANGEABLE_RULES.md` only where one of these points to them.
- **Sources for every keyword or rule job** (plan and review too): follow `verdigris-vocabulary` §3 step 1, rules document and online rulings.
- **Correctness is the goal** for the job's own card, keyword or rule in ordinary play. A rarer case that is still wrong is recorded, never silent, and costs no round: AGENTS.md rule 12.
- CR rules in a brief are quoted by the orchestrator from `docs/MagicCompRules-20250919.txt`.
- The advisor rebuilds the worker's **rule table** (`references/worker-env.md`) from the milestone's diff
  and the CR alone, then compares. "Not covered" in a rare case is a known bug, not a reason for a round. Pay attention to WHEN something happens: triggered or immediate, uses the stack, layer
  order, "at the time". (2026-12-18: layer order, the speed trigger and Mayhem's discard condition were all wrong
  while the suite was green and the reports silent.)
- **Test cards**: compare the Scryfall text in the report with the definition. A difference is an unmet goal (AGENTS.md rule 9).

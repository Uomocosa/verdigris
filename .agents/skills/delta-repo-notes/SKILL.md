---
name: delta-repo-notes
description: verdigris specifics for the global delta-orchestrator skill - integration branch, full suite, brief rules (CR quotes, code placement), build notes. Read by every Delta orchestrator before its first brief.
disable-model-invocation: true
---

# verdigris notes for delta-orchestrator

- Slot folders: `~/.local/share/delta-orch/verdigris-<slot>`; integration branch `delta` (later `main`).
- Build dir per job: `CARGO_TARGET_DIR=~/.cache/cargo-target/verdigris-<slot>-<job>`, seeded from
  `verdigris-<slot>`. Copy `Cargo.lock` in (verdigris + leyline pin the yanked `serde =1.0.229`).
- Pin released tags in the committed `Cargo.toml` (Delta skips the `lele-pins` filter).
- Full fast suite after every merge: `just test` (catches system counts, keyword_samples, CREATURE_TYPES).
- One job = one keyword or one fix.
- Brief template: `.local-run/orchestrator/2026-12-17-delta-stress/draft-worker-brief-template.md`.
- CR rules quoted by the orchestrator from `docs/MagicCompRules-20250919.txt`; "no other CR citations";
  `python3 scripts/check-quotes.py docs/MagicCompRules-20250919.txt <files>` prints `mismatches: 0` before hand-back.
- Code goes in the owning rule file; shared helpers for rule files in a normal `mtds/` module (VRDG002 allows one
  pub fn per rule file).
- Keep structured `bevy::log` lines.
- Evidence: `.local-run/orchestrator/2026-12-17-delta-stress/` (`delta-report.md`, `run-k1-k3.md`).
- Before hand-back the worker runs `just test` once (full fast suite, ~30 s warm): post-merge reds so far were
  repo-wide tests (system counts, non-exhaustive `match`, `use` blocks) that filtered runs miss.

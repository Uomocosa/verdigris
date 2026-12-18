---
name: land
description: Land the merged work of a Delta run in verdigris-delta - full gate once in the parent checkout, one conventional commit with a Delta-Thread trailer. Run by the orchestrator after every worker child is merged into its thread.
disable-model-invocation: true
metadata:
  delta-action: land
---

# land (verdigris-delta) - DRAFT

Run only when the supervisor allowed landing this change, and only in the PARENT checkout
(`/home/uomocosa/Syncthing/[R] Rust/verdigris-delta`), after every child is merged
(`delta --json thread merge --into <parent> <child>` with a non-empty `worktrees` list; every `text_conflicts` resolved and logged).

Shell prefix for every command:
`export PATH="/home/uomocosa/Syncthing/[R] Rust/bin:$HOME/.cargo/bin:$HOME/.local/bin:$PATH"`
Never pipe `just` into tail/head/grep; append `2>&1`. Never `--no-verify`.

## Steps

1. `git status --short` and `git diff --stat`: every changed file belongs to a merged child; anything else → stop and report.
   `git diff -- Cargo.toml` is empty. No `<<<<<<<` left (`grep -rl '^<<<<<<<' crates`).
   Every directory a merge listed under `untracked_directories` exists on disk with its files (Delta does not merge them).
1b. CR quotes: `python3 .local-run/orchestrator/<run>/check-quotes.py docs/MagicCompRules-20250919.txt $( (git diff --name-only --diff-filter=d; git ls-files -o --exclude-standard) | grep '\.rs$')` must print `mismatches: 0`
   (it checks every `/// NNN.Nx text` doc paragraph outside `# Notes` verbatim against the CR). A mismatch → fix the quote in a new child, never reword the CR.
2. Gate, once, in the foreground, at low priority:
   `systemd-run --user --scope --quiet -p MemoryHigh=3G -p CPUWeight=1 -p IOWeight=1 nice -n 19 just fmt 2>&1`, then the same for `just clippy`, `just lint`, `just test-all`.
   A red step: find the culprit child with `delta blame <file>` (kind/thread_name/tool_call_id), fix it in a NEW child (brief a worker) or report; never weaken a test or a lint rule.
3. Commit: one conventional commit per batch (`feat(vocabulary): <keywords>`), body = one line per keyword with its CR rule, then the trailers:
   `Delta-Thread: <parent thread link>` and one `Delta-Worker: <child thread name>` per child.
   No Co-Authored-By or other AI trailer.
4. Push: EXPERIMENT RULE - do NOT push. `origin` of verdigris-delta is the real verdigris repo. Report the commit hash; the supervisor decides when and where it goes.
5. Report: hash, gate result per step with times, tests over 60 s, deviations.

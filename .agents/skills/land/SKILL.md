---
name: land
description: Land one finished effort from a delta-orch slot - refresh on origin/delta, full gate on the exact commit, push to delta, leave the slot at origin/delta. Run by a land worker the orchestrator starts in the slot folder, after every worker child of the effort is merged into its thread.
disable-model-invocation: true
metadata:
  delta-action: land
---

# land (verdigris, Delta slots)

The orchestrator works in a **slot**: its own isolated Delta copy (`~/.local/share/delta-orch/verdigris-<slot>`,
local branch `orch/<slot>`). Several slots run in parallel; `origin/delta` is where they meet.
Run only when the supervisor allowed landing this effort.

Shell prefix for every command:
`export PATH="/home/uomocosa/Syncthing/[R] Rust/bin:$HOME/.cargo/bin:$HOME/.local/bin:$PATH"`
Never pipe `just` into tail/head/grep; append `2>&1`. Never `--no-verify`, never force-push.
Run builds at low priority: `systemd-run --user --scope --quiet -p MemoryHigh=3G -p CPUWeight=1 -p IOWeight=1 nice -n 19 <cmd>`.

## Before starting new work in a slot (also the end state of every landing)

`git status --porcelain` is empty, then `git fetch origin delta && git rebase origin/delta`. A dirty slot means an
unfinished effort: finish or hand it back first.

**Hooks must be installed**: a new slot is a fresh clone without git hooks, so commits and pushes are ungated. Check
`ls "$(git rev-parse --git-path hooks)/pre-push"`; missing → run `just setup` once (on 2026-12-19 no slot had them).

## Steps

1. Checks on the slot checkout:
   - every changed file belongs to a merged child (`delta --json thread merge` listed non-empty `worktrees`; every
     `text_conflicts` resolved and logged); a new folder of the child is missing → its worker runs `delta add <folder>`
     in the child, then merge again (`delta` §3); never copy files in by hand;
   - `git diff origin/delta -- Cargo.toml` is empty unless the effort is about dependencies;
   - no `<<<<<<<` (`grep -rl '^<<<<<<<' crates`);
   - CR quotes: `python3 scripts/check-quotes.py docs/MagicCompRules-20250919.txt $( (git diff --name-only --diff-filter=d origin/delta; git ls-files -o --exclude-standard) | grep '\.rs$')`
     prints `mismatches: 0`. A mismatch → fix the quote (new child), never reword the CR.
2. Commit the effort: conventional commit(s), small (one keyword or one fix each when they stand alone),
   body = one line per keyword/fix with its CR rule, trailers `Delta-Thread: <this thread link>` and one
   `Delta-Worker: <child thread name>` per child. No Co-Authored-By or other AI trailer. Hooks run fmt/clippy/lint.
3. Refresh: `git fetch origin delta && git rebase origin/delta`. A conflict → resolve it (another slot landed
   first), log it, re-run step 1.
4. Gate on the exact commit, once, foreground: `just fmt`, `just clippy`, `just lint`. The test gate is the pre-push
   hook (`just test-all`) in step 5; don't run it twice. How many jobs go in one push (one, or several merged and
   verified jobs) is the orchestrator's call: bigger groups when jobs are small and independent and much work is
   left, one job when it is risky or touches shared code.
   Red → `delta blame <file>` names the culprit child; fix in a NEW child or report. Never weaken a test or a rule.
5. Push: `git push origin HEAD:delta`. The push log must show `just test-all` running; a push that returns in
   seconds had no hook: run `just test-all` at once and report it. Rejected because `delta` moved →
   back to step 3. Never `--force`.
6. Clean up the LANDED jobs only (other jobs of the effort keep running): no worker unit of theirs is
   active (`systemctl --user list-units '<slot>-*'`), then delete each one's build folder
   `rm -rf ~/.cache/cargo-target/verdigris-<slot>-<job>` (~6–11 GB each; the slot's own `verdigris-<slot>`
   stays warm). Their Delta threads stay. When the effort's last job lands, nothing of it may keep running.
   End state: `git status --porcelain` empty and `git log origin/delta..HEAD` empty: the slot is at origin/delta,
   ready for the next effort.
7. Report: pushed hash(es), gate per step with times, tests over 60 s, conflicts, deviations, follow-ups.

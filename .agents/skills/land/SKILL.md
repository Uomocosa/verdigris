---
name: land
description: Push one milestone of verdigris - take a fixed commit of the shared folder into the push clone, check it, push it to delta through the full-suite hook, then clean up the landed jobs. Run by a land worker the orchestrator starts, after the milestone's jobs have landed in the shared folder.
disable-model-invocation: true
metadata:
  delta-action: land
---

# land (verdigris)

Workers land their jobs in the **shared folder** (`/home/uomocosa/Syncthing/[R] Rust/verdigris-delta`, branch
`delta`). You push from the **push clone** (`/home/uomocosa/Syncthing/[R] Rust/verdigris-push`), so the shared folder can
move on while the suite runs. Never edit, build or commit in the shared folder, except step 4.

Shell prefix for every command:
`export PATH="/home/uomocosa/Syncthing/[R] Rust/bin:$HOME/.cargo/bin:$HOME/.local/bin:$PATH"; unset CARGO_TARGET_DIR`
(the push clone then builds in its own folder). Never pipe `just` into tail/head/grep; append `2>&1`. Never `--no-verify`,
never force-push. Run builds and the push at low priority:
`systemd-run --user --scope --quiet --slice=agents.slice -p CPUWeight=1 -p IOWeight=1 nice -n 19 <cmd>`.

## Steps

1. **Fix the commit**: the brief names it, else the shared folder's HEAD. In the push clone (missing → `git clone` the GitHub
   repo there, `just setup`): `git status --porcelain` is empty; then
   `git fetch origin && git fetch "<shared folder>" delta && git checkout --detach <commit>`.
   The hook must exist: `ls "$(git rev-parse --git-path hooks)/pre-push"`; missing → `just setup`.
2. **Checks**, all against `origin/delta`:
   - `git log --oneline HEAD..origin/delta` is empty; otherwise step 4;
   - every commit belongs to a job of the milestone;
   - `git diff --stat origin/delta -- ':(glob)**/Cargo.toml' ':(glob)**/lele.toml' justfile prek.toml` is empty, unless a job is about exactly that;
   - no conflict markers (`grep -rlE '^(<<<<<<<|>>>>>>>)' crates`), no `Co-Authored-By` in the commit messages;
   - CR quotes: `python3 scripts/check-quotes.py docs/MagicCompRules-20250919.txt $(git diff --name-only --diff-filter=d origin/delta | grep '\.rs$')`
     prints `mismatches: 0`. A mismatch → report it; never reword the CR.
3. **Push**: `git push origin HEAD:delta`. The pre-push hook runs `just test-all`; don't run it beforehand too. A push that
   returns in seconds had no hook: run `just test-all` at once and report it. Red → nothing was pushed: `delta blame <file>`
   in the shared folder names the job responsible; report it, the fix is a new job. Never weaken a test or a rule.
4. **`origin/delta` has commits the shared folder lacks** (pushed from another PC): in the shared folder, when it is clean:
   `git fetch origin delta && flock .git/orchestrator.lock git rebase origin/delta`. Conflict →
   `git rebase --abort` and report. Then start again at step 1 with the new HEAD.
5. **Clean up the landed jobs only**: none of their units is active (`systemctl --user list-units '<epic>-*'`), then delete each
   one's build folder `~/.cache/cargo-target/verdigris-<epic>-<job>`. Their Delta threads stay.
6. **Report**: pushed hashes, result and time of each step, the suite's summary line, tests over 60 s, deviations, follow-ups. The hook's `Passed` line proves previews
   and `_slow`. After the push, build and run nothing: the numbers come from the saved suite file only.

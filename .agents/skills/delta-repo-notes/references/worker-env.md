# Standing rules for every edit agent in verdigris

Besides the skill `delta-worker`. Read this first, then the epic's `worker-env.md` in the work dir (it wins over this file), then your brief.

Do the job yourself in this turn. Never start subagents. Don't end your turn until the job is done or a stop rule applies, and never while a build or test still runs.

## Setup
- Every shell call starts with `export PATH="/home/uomocosa/Syncthing/[R] Rust/bin:$HOME/.cargo/bin:$HOME/.local/bin:$PATH"`. `CARGO_TARGET_DIR` is set for you: don't change it.
- Commit hooks, at the start of every round: `prek install -t pre-commit -t commit-msg`. Never `just setup`: it adds the pre-push hook, which runs the full suite at every landing.
- `<int>` in `delta-worker` "Landing" is `main`.

## Work
- Read `AGENTS.md` "Verdigris rules" and "How to iterate", then in full the files your brief names. The report starts with `Read: <those files>`.
- **Protected**: `lele.toml`, `Cargo.toml`, `Cargo.lock`, the justfile, `prek.toml`, hooks and lint config. No `#[allow(clippy::..)]`, no new flags, commands or recipes. You need one → stop and report.
- Quote only CR sentences found in `docs/MagicCompRules-20250919.txt` (`grep -nE "^<number>"`). Keyword or rule job: sources as `verdigris-vocabulary` §3 step 1 says.
- A plan's "after" snippets were never compiled, and its line numbers move: grep for the names.
- Code goes in the owning rule file; a helper that several rule files need goes in a normal `mtds/` module (VRDG002: one pub fn per rule file). Keep structured `bevy::log` lines.
- A builder, constant or type goes away or gets a new name: grep the old name in code, docs, `.opencode/skills` and `.agents`. Both are yours.
- Before changing production code on a red test, check the test's own setup (unanswered prompt, missing mana, wrong step).
- A red test surprises you → load `definition-logging`.

## Running things
- `just tp <package>` runs all tests of one package: `verdigris-rule-engine`, `magic-vocabulary`, `verdigris-lint`, `verdigris-parser`. "cannot specify features for packages outside of workspace" = wrong name. "0 tests run" exits 0 but is a failure.
- Every cargo run prints ``invalid type: boolean `true` .. allow-unwrap-in-tests`` from a dependency's test crate: ignore it. Only the exit code and the last error count.
- Never `just test`: the push runs it. Give `just tp` the longest time limit you have: the queue counts too.

## Before you commit
`cargo fmt`, then `just lint 2>&1` and `just clippy 2>&1` until both are clean. Then
`python3 scripts/check-quotes.py docs/MagicCompRules-20250919.txt <every .rs you changed or added>` prints `mismatches: 0`.

## Report (besides `delta-worker`)
- **Rule table**, in the `-details` file: one row per sentence of every CR rule in your brief: the `file:line` that implements it and the test that proves it, or
  "not covered" and why. Say WHEN each thing happens: immediately, or triggered and on the stack.
- Each source (CR number, or link and date) with the sentence that decides. No ruling found: where you looked.
- Each new or changed test card's Scryfall text next to its definition, line by line.
- "No card in the pool reaches this case" is a claim: grep the test cards for the effect and name the search.
- Each new public name with a call site, each difference from the plan, new `# Notes`, files changed outside the plan's list and why.

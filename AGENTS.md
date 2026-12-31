# AGENTS.md

## Project overview

verdigris enforces the MTG Comprehensive Rules in Bevy, headlessly and with multiplayer.
The rules text lives in `docs/MagicCompRules-20250919.txt`.

## Branches

All work happens on the branch `main`. Read `docs/WORKFLOW.md` before changing anything: it says
which folder is for what and how work reaches GitHub.
Every commit-sized job adds its own file `docs/branch-notes/<branch>/<YYYY-MM-DD>-<job>.md` (sections in `docs/branch-notes/README.md`).
Crate folders may have their own `AGENTS.md` with extra rules for that crate.

## Build, lint, and test

Every shell call starts with the tool path:
`export PATH="/home/uomocosa/Syncthing/[R] Rust/bin:$HOME/.cargo/bin:$HOME/.local/bin:$PATH"`

Run tasks through the justfile; never pipe `just` into `tail`/`head`/`grep` (append `2>&1`).

```bash
just fmt        # cargo fmt --all -- --check
just clippy     # clippy, warnings deny
just lint       # lele-lint, lele-bevy-lint and the verdigris rules on every crate
just tp <pkg>   # all tests of one package: once, when everything is written
just test       # fast suite, excludes tagged previews/_slow; the pre-push hook runs it
just test-all   # fast suite + previews + slow (pre-push hook)
just ci         # build + full prek gate
```

`tp` and `test` wait in a queue: one test build at a time on this PC. No output for a while means waiting, not hanging: give the
command the longest timeout you have and don't start it twice.

### How to iterate

1. **Write** all the code and its tests (rule 6) with only `just clippy 2>&1` until it compiles without warnings. It also checks the test code, and the commit hook reuses
   its result; `cargo check` would do the same work a second time. At most three run at once on this PC, so it may wait. It runs no test: never report it as one. `CARGO_TARGET_DIR` must be set (it is in a Delta
   worker copy); otherwise prefix `CARGO_TARGET_DIR="$(just --evaluate CARGO_TARGET_DIR)"`.
2. **Test once**: `just tp <pkg> 2>&1` for each package you changed. Red → read every failure, fix them together, compile, then run again. "0 tests run" is a failure.
   The same test still red after a fix you expected to work → stop and report (what you expected, what happened, likely causes).
3. The whole suite runs only in the pre-push hook: don't run it beforehand.

Once at the end, before the commit: `cargo fmt`, then `just lint` and `just clippy`, each until clean; it shows all its errors at once, so fix them together.
The commit hooks run the same three, one after the other, and stop after the first that fails.

If a git hook fails on your own change, fix it; for any other cause, stop and report it. Never use `--no-verify`.

## Code style

- Rust 2024, nightly toolchain pinned in `rust-toolchain.toml`; formatting via `just fmt`.
- Errors are `thiserror` enums; no `unwrap`/`expect`/`panic` in production code.
- One primary item per file, named after it; methods are `#[atomic_delegates]` shells with bodies in `mtds/`.
- Tests live inline (`#[cfg(test)]`) and each non-trivial file ends with a `test_usage` test (except `__comprehensive_rules__/` files, whose tests are named for the behaviour they check, test-card fixtures, which have none, and keyword files under `src/keywords`, which have none).
- Never add `#[allow(clippy::…)]` for pedantic/nursery without explicit user approval.
- Never write `unsafe` or a C function (`extern "C"`, `#[no_mangle]`) without explicit user approval; libraries that use them inside are fine: see the gate in the `lele-rs` skill.
- Every claim about existing code cites a `file:line` you actually read.
- Load the `verdigris-style` skill before writing or reviewing Rust here; repo-specific style decisions live there.
- Load the `verdigris-testing` skill before writing, moving, merging, deleting or reviewing a test here; it is the only home for test rules.
- Load the `verdigris-vocabulary` skill before adding a card, card effect, keyword, trigger or rule change: it maps Oracle words to the building blocks (events, definitions, filters, conditions, effects, rule changes) and says when a new block is allowed.
- Read the `verdigris-linter-rules` skill before touching `__comprehensive_rules__/`; it lists the enforced and future verdigris lint rules.
- Load the `verdigris-convert-rule` skill before converting a rule, or writing or reviewing one in `plugins/magic/rules/__comprehensive_rules__/`; it is the one page for a converted rule.
- Before touching `__comprehensive_rules__/`, game actions, card effects or rule-changing cards, read `.opencode/skills/verdigris-rules-style/SKILL.md` and its `references/CHANGEABLE_RULES.md` in full (open the files even if you can't load skills).

## Refactor candidates

`docs/refactors/` holds one file per cleanup that was noticed but not done.
- When planning a refactor, or a job in code a file names, read it and propose the matching ones next to the requested work. The user picks.
- When you notice one, add a file, or add a `Seen:` line to the existing one.
- Don't do one without the user's yes. The job that does it deletes its file.

- **Entries**: file name a kebab slug. Format:

```markdown
# <one-line title>

Seen: <date>, <where it was noticed>
Where: <files>
Why: <what it costs>

Before: <code or one sentence>
After: <code or one sentence>
```

## Working with AI assistants

1. Read the relevant files and existing patterns before changing anything.
2. Follow "How to iterate".
3. Keep the change behaviour-preserving unless the task says otherwise.

## Verdigris rules

1. One file per CR rule: `crates/rule-engine/__comprehensive_rules__/r<num>[_<letter>]_<slug>.rs` while the rule is still in the engine, `plugins/magic/rules/__comprehensive_rules__/r<num>[_<letter>]_<slug>.rs` once converted (`verdigris-convert-rule` says which form a rule is in and how it moves); its doc comment quotes the CR text (docs/MagicCompRules-20250919.txt). Still in the engine, the `pub fn` named after the file is the rule's system or, if the sentence needs several, it returns them `.chain()`ed; those systems are private in the same file. Converted, it is a plain function returning `Outcome` (or `Result<Outcome, Waiting>`). A different CR rule is a different file: 502.3 announces the untap, 701.26b says what untapping does.
2. Card text is the syntax. A `CardDefinition` reads like the printed Oracle text: use the card's own words (`YOU`, `OPPONENT`, `ANY`, `target`, `HAND.of(YOU)`, `damage(3)`, `destroy()`). Never rewrite card text into engine terms in a card definition; if a card can't be written that way, the syntax grows to fit it.
3. Card definitions describe; the engine (`__comprehensive_rules__` rules — systems still in the engine, plain functions once converted) orchestrates. Relative words (YOU, OPPONENT, ANY) are resolved against the controller at rule time and must work for any number of players (2+).
4. Game state is absolute: a real card is in a real zone entity (`InZone(zone)` + `Owner(player)`), never a relative zone.
5. A rule system only reads world state and writes messages/choices/components. No time, no randomness except a seeded `GameRng` resource, no input.
6. Tests are mainly `MockGame` scenarios, and a bug fix starts RED by extending an existing test: see `verdigris-testing`.
7. Tests drive the game only through `MockGame` builder setup and player actions, never `app.world_mut()` writes: see `verdigris-testing`.
8. One behaviour, one test: extend the existing test of the same scenario, named for the behaviour: see `verdigris-testing`.
9. Test cards use their real MTG names and real Oracle text (Grizzly Bears, Lightning Bolt, Murder).
10. verdigris-lint logic waits for the user's explicit go.
11. Before any rule, keyword, card effect or definition change, do the rules check in `verdigris-vocabulary` §3 step 1: quote the owning rule with all its sub-rules, its definitions, the rules that change it (replacement, look back, layers, removal from combat), and list the cards that interact with it. Never model a rule from memory. This applies to proposals, reviews, plans and answers too, not only edits: grep `docs/MagicCompRules-20250919.txt` and quote the exact sub-rule (e.g. 702.10c, not "702.10a") before saying what a keyword or rule does; if the file has no answer, check Scryfall/Gatherer rulings online and cite them (fetch Scryfall only as the `scryfall` skill says: curl with User-Agent + Accept, never WebFetch).
12. Behaviour follows the Comprehensive Rules. The job's own card, keyword or rule works as the CR says in ordinary play, and nothing that worked before breaks. A rarer case that is still wrong is recorded, not chased (`definition-work-terms`): the real scenario as a red test with `#[ignore = "known bug: <what is wrong>; expected: <CR rule or ruling>; fix: <proposal>"]`, the difference in that rule file's `# Notes` quoting the CR words it misses, and a line in the report. Then the job goes on: no extra round for it. A difference is never silent. No test can reach the case: the `# Notes` and the report line are enough. A missing feature stays `needs <feature>: <why>` (rule 7).

## Shared work directory

Plans, briefs, reports, logs and scratch files go in
`<repo>/.local-run/orchestrator/<YYYY-MM-DD>-<topic>/` (gitignored).
Never create task files in `~/.claude/`, `~/.opencode/`, `~/.config/`, `/tmp`, or a session scratchpad.

## Card definitions and domains

Before writing or reviewing card definitions or adding domain items, read
`.opencode/skills/verdigris-style/references/RATIONALE.md` and `.opencode/skills/verdigris-style/references/SMELLS.md` (verdigris-specific; they extend the fleet
lele-syntax-rs RATIONALE/SMELLS).
Card modelling follows the printed card and the Comprehensive Rules; see RATIONALE "CardDefinition mirrors the printed card" and SMELLS "Field or ability variant with no CR counterpart".

## lele.toml is user policy

**CRITICAL: NEVER change a repo's `lele.toml` unless the user specifically requested that change in this conversation.**

- A lint error is fixed in the code, not in the config. If a rule looks wrong, or two rules seem to contradict each other, stop and show the user both diagnostics.
- Do not add an exemption, a `level = "off"`, or a `reason` on your own initiative.
- When the user does ask, make exactly that change, and put their request in the commit trailer `Lele-Config-Request: <their words>`. The `lele-config-guard` commit-msg hook rejects a `lele.toml` change that has no trailer.
- Every rule is opt-in: a rule runs only if its table is listed in `lele.toml`; turning one off or exempting a path needs a `reason`. `lele-lint --check` validates the file.
- Every lint run prints a "lele.toml relaxes rules" banner. Mention any new line in it to the user.
- Fixture configs under `lele-lint-test-crates/`, `rule_examples/`, `interactions/` and `tests/fixtures/` are test data. Linter work may edit them.

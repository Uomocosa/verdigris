# AGENTS.md

## Project overview

verdigris enforces the MTG Comprehensive Rules in Bevy, headlessly and with multiplayer.
The rules text lives in `docs/MagicCompRules-20250919.txt`.

## Parallel branches

Several branches work on verdigris at once, one per domain, each in its own clone. Read
`docs/WORKFLOW.md` before changing anything: it lists each branch's home area
(`git branch --show-current`) and how merges to `main` work.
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
just t <pat>    # nextest, only tests whose path matches <pat> (~1-2s warm)
just tp <pkg> <pat>  # filtered tests of one package (builds only its test binaries)
just test       # fast suite, excludes tagged previews/_slow (~30s warm): once, before committing
just test-all   # fast suite + previews + slow (pre-push hook)
just ci         # build + full prek gate
```

`t`, `tp` and `test` wait in a queue: one test build at a time on this PC. No output for a while means waiting, not hanging: give the
command the longest timeout you have and don't start it twice.

### How to iterate

In a job of a milestone (`definition-work-terms`) you only write and compile, tests included; they run once per milestone. The steps below are for a bug fix, for the
milestone's test job, and for work outside a plan.

Repeat per behaviour; a job with several separate behaviours doesn't write them all before the first test run.

1. **Start**: write the test (rule 6) and run it once with `just tp <pkg> <pat>`: it fails, for the reason you expect.
2. **Iterate**: write the code with only `cargo check -p <pkg> --tests --all-features 2>&1` until it compiles. It also checks the test code, takes
   seconds and doesn't queue. A check runs no test: never report it as one. `CARGO_TARGET_DIR` must be set (it is in a Delta
   worker copy); otherwise prefix `CARGO_TARGET_DIR="$(just --evaluate CARGO_TARGET_DIR)"`.
3. **Conclude**: `just tp <pkg> 'a|b|c' --no-fail-fast`, all the tests you need in one call, and again only after an edit. Red → read every failure, fix them together, check, then run again. "0 tests run" is a failure.
   The same test still red after a fix you expected to work → stop and report (what you expected, what happened, likely causes).

Once at the end: `just fmt`, `just lint`, `just clippy` until clean, then `just test` (not in a job of a milestone).

If a git hook fails, stop and report the root cause; never use `--no-verify`.

## Code style

- Rust 2024, nightly toolchain pinned in `rust-toolchain.toml`; formatting via `just fmt`.
- Errors are `thiserror` enums; no `unwrap`/`expect`/`panic` in production code.
- One primary item per file, named after it; methods are `#[atomic_delegates]` shells with bodies in `mtds/`.
- Tests live inline (`#[cfg(test)]`) and each non-trivial file ends with a `test_usage` test (except `__rules__/` files, whose tests are named for the behaviour they check, test-card fixtures, which have none, and keyword files under `src/keywords`, which have none).
- Never add `#[allow(clippy::…)]` for pedantic/nursery without explicit user approval.
- Every claim about existing code cites a `file:line` you actually read.
- Load the `verdigris-style` skill before writing or reviewing Rust here; repo-specific style decisions live there.
- Load the `verdigris-vocabulary` skill before adding a card, card effect, keyword, trigger or rule change: it maps Oracle words to the building blocks (events, definitions, filters, conditions, effects, rule changes) and says when a new block is allowed.
- Read the `verdigris-linter-rules` skill before touching `__rules__/`; it lists the enforced and future verdigris lint rules.
- Before touching `__rules__/`, game actions, card effects or rule-changing cards, read `.opencode/skills/verdigris-rules-style/SKILL.md` and its `references/CHANGEABLE_RULES.md` in full (open the files even if you can't load skills).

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
2. Follow "How to iterate". Skip the final `just test` only if you push right after: the pre-push hook runs it.
3. Keep the change behaviour-preserving unless the task says otherwise.

## Verdigris rules

1. One file per CR rule, `crates/rule-engine/__rules__/r<num>[_<letter>]_<slug>.rs`; its doc comment quotes the CR text (docs/MagicCompRules-20250919.txt). The `pub fn` named after the file is the rule's system or, if the sentence needs several, it returns them `.chain()`ed; those systems are private in the same file. A different CR rule is a different file: 502.3 announces the untap, 701.26b says what untapping does.
2. Card text is the syntax. A `CardDefinition` reads like the printed Oracle text: use the card's own words (`YOU`, `OPPONENT`, `ANY`, `target`, `HAND.of(YOU)`, `damage(3)`, `destroy()`). Never rewrite card text into engine terms in a card definition; if a card can't be written that way, the syntax grows to fit it.
3. Card definitions describe; the engine (`__rules__` systems) orchestrates. Relative words (YOU, OPPONENT, ANY) are resolved against the controller at rule time and must work for any number of players (2+).
4. Game state is absolute: a real card is in a real zone entity (`InZone(zone)` + `Owner(player)`), never a relative zone.
5. A rule system only reads world state and writes messages/choices/components. No time, no randomness except a seeded `GameRng` resource, no input.
6. Tests are mainly `MockGame` scenarios: defaults are 2 players, 20 life, 12 Grizzly Bears in each library, empty hand/graveyard/battlefield, turn 1 P1 precombat main. Tests override only what differs, perform player actions, and assert each state. A bug fix starts RED: first make an existing test fail by adding one step or one assert to it. New behaviour gets its test the same way, together with the code. Write a new test only if no existing test can reach the situation, and say which ones you checked. A refactor adds no test.
7. Tests drive the game only through `MockGame` builder setup and player actions (`act`, `pass_priority`, `pass_priority_all`, `end_turn`). They never write messages or insert or change components with `app.world_mut()`; reading components in asserts is fine, and so is a `run_system_once` that only reads a `SystemParam`. When no action can reach a state yet, write the test as the real scenario and mark it `#[ignore = "needs <feature>: <why>"]`, never `todo!()`, a comment or a log. The one accepted exception is `r608_2b_illegal_targets.rs`.
8. One behaviour, one test: search for a test of the same scenario (same card, action or rule) and extend it; keep only one, named for the behaviour it checks.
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

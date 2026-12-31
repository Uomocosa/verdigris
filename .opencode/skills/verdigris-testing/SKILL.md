---
name: verdigris-testing
description: |
  Use before writing, moving, merging, deleting or reviewing a test in verdigris.
  The only home for verdigris test rules: the MockGame shape, driving the game,
  fixtures, test levels, when a test is written, and what a test module may hold.
---

# verdigris-testing

The only place for verdigris test rules. `verdigris-style`, `verdigris-rules-style`
and AGENTS "Verdigris rules" 6-8 point here; when tests run is `delta-worker` and
AGENTS "How to iterate", not here.

## 1. The shape: setup, look up, act, assert

Tests are mainly `MockGame` scenarios (the verdigris form of SMELLS S10). The defaults are 2 players, 20 life,
12 Grizzly Bears in each library, empty hand, graveyard and battlefield, and
turn 1 with P1 in the precombat main step. Override only what differs, perform
player actions, and assert each state.

Right after `MockGame::new(...)`, look up every card the test uses with
`exactly::<N>(CARD)?`. Then write the actions as one `game.play([...])` script
built from the verb helpers (`cast`, `targeting`, `activate_ability`,
`declare_attackers`, `declare_blockers`, `play_land`, `discard`, `pass_to`),
then assert. Tests return `TestResult` and use `?` on every lookup and `play`,
also in tests that expect an error. Only the expected failure keeps
`unwrap_err()`, and the turbofish stays explicit.

```rust
// Good: lookup before play
let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
game.play([p1.pass_to(DECLARE_ATTACKERS), p2.pass_to(DECLARE_ATTACKERS), p1.declare_attackers([bears])])?;
assert!(game.app.world().get::<cards::Attacking>(bears.into()).is_some());
Ok(())

// Bad: play first, look up after
game.play([p1.pass_to(DECLARE_ATTACKERS), p2.pass_to(DECLARE_ATTACKERS)]).unwrap();
let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
```

`play` starts the `pass_to` auto-passes only once every player's `pass_to` is
listed. An action that must happen in a step goes after all of them as its own
entry, never chained onto `pass_to` (that declares before the step starts).
Chains with no `pass_to` are fine.

Only a card that did not exist at setup (a token) is looked up later, right
after the step that creates it. An end-state check uses `.has(card)`.

One game per test. Several checks on the same game are one test: splitting
them would play the game again.

An end state written in the setup's words is checked with `game.expect([..])`
(such as `P1.hand([..]).empty_graveyard().mana_pool(..)` and `P2.life(17)`):
only what is written is checked, a written zone must match exactly (order
aside), and one failure reports every difference at once. A setup word that
cannot be checked there is an error in `expect`, and facts about one card
stay single asserts.

**Why:** the reader learns what is on the table before what happens to it, and
a lookup after `play` silently depends on the card not having moved.

## 2. Driving the game

Tests drive the game only through `MockGame` builder setup and player actions.
A legal action has a verb (`p1.concede()`); if one is missing, add it in
`crates/rule-engine/src/testing/mock_game/` instead of using raw `game.act(..)`.
Answering a hook (`ChooseMay`, 103.6) is a legal action too: it has no verb
yet, so the next test that needs it adds `choose_may` there. Raw `game.act(..)`
stays only in tests that check the engine rejects an action
(`game.last_rejection()`).

Never write messages, and never insert or change components with
`app.world_mut()`. Reading components in asserts is fine, and so is a
`run_system_once` that only reads a `SystemParam`. There is no raw
`game.app.update()` either: a battlefield static applies after the first
`pass_priority` step, a full pass rotation also ends the step (pools empty),
and `p.pass_to(STEP)` reaches a later step.

## 3. Levels, names and fixtures

Each scenario is tested at exactly one level (RATIONALE §21, SMELLS S12):

| Level | Where | What it tests |
|---|---|---|
| Method | `mtds/…` `test_usage` | how to call it, one minimal case; honest corners as `#[rstest]` |
| Rule | `__comprehensive_rules__/` with `MockGame`, no `test_usage` (the folder in `crates/rule-engine/` still in the engine, or in `plugins/magic/rules/` once converted) | one rule at a time, the smallest setup that shows it; a converted rule also has a test that runs it from WASM (`verdigris-convert-rule`, "From old file to landed" step 6) |
| Keyword | `crates/rule-engine/tests/keywords/<keyword>.rs` with `MockGame` | a keyword's behaviour, wherever its cost or effect is paid or lands |
| Scenario | `tests/` (planned, does not exist yet) | several rules interacting, an expected outcome, detailed asserts |

A method test does not repeat what its rule test shows. A `tests/` scenario
exists only when several rules interact.

A keyword file has no tests; a game test covers it, meaning the game test
fails when that part of the keyword is removed. That game test lives in the
keyword level above, in the file named after the keyword without its CR
number, not in the file of a general rule that happens to pay its cost. When
a test exercises two keywords, it lives in the file of the keyword whose
behaviour it checks. The mount that includes those files is a test-only
module declaration; where the linter allows that declaration decides its
home, which is a lint question, not a test-placement question.

A test about a rule itself stays in the rule's file: the normal case, the
refused case, what only that rule decides, and a test that can only reach a
private helper of that file. Everything else about a keyword that the rule
merely pays, announces or applies moves to the keyword file, unchanged
apart from its imports.

Name a rule test for the behaviour it checks, not for the rule id: the file
name already carries the ids.

```rust
// Bad
fn r702_19b_trample_assigns_excess_damage_to_the_defending_player()

// Good
fn trample_assigns_excess_damage_to_the_defending_player()
```

Cards in tests come from `testing` fixtures (`testing::GRIZZLY_BEARS`, …; call
`(FIXTURE.definition)()` where a `CardDefinition` is needed), never built by
hand in a test (RATIONALE §20, SMELLS S11). A missing card gets a new fixture in
`crates/rule-engine/src/testing/cards/`, registered in three places: the module and
`pub use` in `crates/rule-engine/src/testing/cards/mod.rs` and its `ALL_CARDS` line in
`crates/rule-engine/src/testing/cards/all_cards.rs`. A new fixture is a real card
whenever the engine can express its whole printed text; `TEST_*` cards are
placeholders until enough rules exist for a real card, and never added when a
real card fits. A static ability of a permanent reaches only the battlefield;
to change an event for a card on the stack or in a library, give that card its
own replacement.

The crate's own tests use `crate::testing`: the dev-dependency enables the
`testing` feature for the crate itself, and `src/lib.rs` gates `pub mod
testing` on it.

**Why:** one copy of each card and each scenario, so a rules change touches
one place.

## 4. When a test is written

There is no budget of tests, and no fixed number. A test exists only for
behaviour that no test shows yet.

Every test, by reuse, in this order:

1. an existing test of the rule, extended with one more step or assert;
2. an existing test of a neighbouring rule that already reaches the situation;
3. a new test, only if the first two cannot show it.

One behaviour, one test: search for a test of the same scenario (same card,
action or rule) and extend it. Keep only one, named for the behaviour it
checks.
Same line coverage doesn't prove a duplicate. Before deleting a test, name the wrong engine that
only it would catch; if there is one, keep the test or move its check into the other.

A known bug's test was seen red when it was recorded: its fix only removes the
`#[ignore]`. Any other test (a new bug, new behaviour, or a
refactor's changed assert) is written together with the code, by the same
reuse order, and runs in the job's one test run; it is not run red first.
A refactor adds no test: players see the same game, and an assert on internal
bookkeeping becomes one on what players see. A refactor that uncovers a CR bug
becomes a fix with its own test.

A new test's report line says which behaviour it shows, and which existing
tests were checked and why they cannot show it. No such line, no test. Reports
state tests added, extended, merged and removed; the milestone review checks
them against these rules.

An interaction found during a review goes into an existing game when one
reaches it. Not every combination gets a test: only one where the engine does
something no tested case does. "Paid / not paid / declined / not enough mana"
is tested once at the shared mechanism, not again for each keyword that uses
it. A job that touches a test file also merges the duplicates it sees there.

## 5. What a test module may hold

A `#[cfg(test)]` module holds only:

- test fns, `use`, and a `const` used only in that file;
- a type or fn that is the input of a macro test, where the macro crate needs
  something to expand.

Everything else goes in `testing/`: search there first, extend what exists,
only then add. A helper that drives the game becomes a `MockGame` or player
verb, not a local fn.

## 6. Tests that cannot reach the game yet

When no player action can reach a state yet, write the test as the real
scenario and mark it:

```rust
#[ignore = "needs <feature>: <why>"]
```

Never `todo!()`, a comment or a log. The one accepted exception is
`r608_2b_illegal_targets.rs`. A wrong-but-reachable case is a known bug, not
this: AGENTS rule 12 and `definition-work-terms` say how to record it.

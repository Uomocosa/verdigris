---
name: verdigris-convert-rule
description: "Use before converting, writing or reviewing a rule in plugins/magic/rules/__comprehensive_rules__/ in verdigris: a plain function returning an Outcome that runs natively and from WASM. Covers rewriting a rule still in the engine in that shape and landing it. A rule still in crates/rule-engine is written the old way in verdigris-rules-style, not this skill."
---

# Convert a rule

Verdigris now has two homes for Comprehensive Rules files. A **converted** rule lives in
`plugins/magic/rules/__comprehensive_rules__/`, is a plain function, and runs natively and from
WASM. A rule **still in the engine** lives in `crates/rule-engine/__comprehensive_rules__/` and is
written the old way (`verdigris-rules-style`): a Bevy system, or a small chain of them. This skill
is only about the converted form. Never write a converted rule as a Bevy system: no `Query`, `Commands`,
`MessageReader` or `MessageWriter` in the rule file. The engine wrapper outside the file does that
work; the rule says what happens.

Before converting, load `verdigris-style`, `verdigris-rules-style` (with its `references/`), `verdigris-vocabulary`
(§3 step 1 is the rules check, and §4 and §6 decide new words) and `verdigris-testing`, and read the
writing rules in `AGENTS.md`. When picking which rule is next, or when a conversion is blocked on a
missing word, read `references/order.md`.

Somebody who has never seen this repo should be able to convert a simple rule from this page alone:
the style first, then the steps, then exactly which files move.

## Files to imitate

| For | Look at |
|---|---|
| a trigger | `plugins/magic/vocabulary/src/keywords/r702_83a_exalted.rs`, `r702_108a_prowess.rs`, `r702_21a_ward.rs` |
| a condition, a comparison | `plugins/magic/vocabulary/src/keywords/r702_100a_evolve.rs`, `r702_112a_renown.rs` |
| "you may ... if you do" | `plugins/magic/vocabulary/src/keywords/r702_101a_extort.rs`, `r702_85a_cascade.rs` |
| a "can't" | `plugins/magic/vocabulary/src/keywords/r702_9b_flying.rs`, `r702_111b_menace.rs` |
| a rule that checks the game | `plugins/magic/rules/__comprehensive_rules__/r704_5a_zero_life.rs` |
| a rule that asks | `plugins/magic/rules/__comprehensive_rules__/r704_5j_legend_rule.rs` |
| a rule that carries out an event | `plugins/magic/rules/__comprehensive_rules__/r701_17a_mill.rs` |

Never imitate a rule that still has `Query`, `Commands` or `MessageReader` in it: it is waiting to be
rewritten. The examples below are the converted rules as they are now: cite the file, do not copy its
body from memory or from a sketch.

## The points

1. **The body reads like the CR sentence**, same words, same order.
2. **Nothing specific: general words that mix.** The most important point. Something that can be said
   by combining words doesn't get a word of its own.
   `permanent() & LEGENDARY`, not `legendary_permanents()`; `a.name() == b.name() && a.controller() == b.controller()`, not `with_the_same_name_and_controller()`.
3. **Who does it comes first, the condition last.** `player.lose_the_game().when(player.life() <= 0)`
   (in `r704_5a_zero_life.rs`).
4. **One idea, one word**, the shortest one; base form (`gain_life`, not `gains_life`).
5. **A rule receives only what it uses**, and its first line says what kind of rule it is:

   | It receives | It is |
   |---|---|
   | `loss: LoseLife` | what this event does, once per event, after everything that changes or replaces it (614) |
   | `loss: Did<LoseLife>` | something that follows once it has happened |
   | `damage: Vec<DealDamage>` | the same as the first, but it needs all events of this moment together |
   | `game: &Game` | looks at the game; alone or beside an event |

   `Attempt<LoseLife>` exists too, for the rules that handle replacing and preventing.
   One event or a `Vec`: whichever this rule needs, neither is the standard form.

   What compiles today is narrower, and a converted rule must use a form that exists. The plugin
   surface (`crates/plugin/src/__traits__/wasm_rule.rs`) takes a plain function of one of these
   shapes: one heard event by value (`Fn(E) -> Outcome`, `E` a `Heard` event), `Fn(&Game) -> R`,
   `Fn(&Events) -> R`, `Fn(&Game, &Events) -> R`, `Fn(&Game, E) -> Outcome`, or `Fn() -> RuleList`, where `R`
   is `Outcome` or `Result<Outcome, Waiting>`. The converted rules use: mill, tap and untap take their
   event by value, 119.3 is `rules![lose_life, gain_life]` (each function takes `&LoseLife` / `&GainLife`),
   120.3c takes `(&Game, DealDamage)`, and the others take `&Game`.
   A rule that reads events and the game also gets those events natively (`game_and_events_rule` beside
   `game_rule`/`event_rule`) and from WASM, without writing a second `Did` for them.
   A `Did<…>`, `Attempt<…>` or `Vec<…>` parameter has no converted example yet: if a rule seems to
   need one, that is a missing word to show the user (step 3 below), not a shape to invent in the
   rule file. A per-event rule also needs its event in `crates/plugin/src/__traits__/heard.rs`
   (`Mill`, `LoseLife`, `GainLife`, `Tap`, `Untap`, `LoseGame`, `DealDamage` today); an event that is not heard needs that
   word first, shown to the user like any new word.
6. **A rule says what happens; the engine does it.** No queries, commands, logs or bookkeeping.
7. **No card, keyword or special case by name in a general rule.** It belongs to that card or keyword.
8. **Reuse first**: the words and helpers that rules and keywords already have. A new word must be
   useful to others too, and is shown to the user.
9. **No check the CR doesn't have.** "Fewer than two: stop" is not in 704.5k; the right question
   makes it unnecessary, as in `r704_5k_world_rule.rs`.
10. **Names are nouns of the game**: `copies`, `kept`, `attacking_player`, not `result` or `filtered`.
    In a closure, the name of what comes in: `|loss|`, `|attack|`, `|died|`, not `|it|`.
    **Name the subject first, then say the sentence. Always, also in a one-line rule.** The first
    line takes the subject out of the event or the game; the last line only says what happens to it:
    `let permanent = untap.permanent;`, then `permanent.becomes(!TAPPED)`.
    `put(..)` gets a name, never a search: `let copies = game.all(..);`, then `put(copies)`.
    One sentence about every player or object of a kind reads as one:
    `game.each(PLAYER).with(|player| player.life() <= 0).lose_the_game()`; the closure's value is named
    after what it is (`player`, `creature`). `game.all(..)` is for rules about the group (704.5j, 704.5k).
11. **Short notes**: the CR quote, then only differences from the CR and open cases. How the engine
    works inside doesn't belong there.
12. **An action that changes nothing didn't happen.** Decided once in the engine, so no rule checks
    it: 0 life gained is no life gain (119.9), an untapped permanent can't be untapped (701.26b).

**Size: no limit and no number.** Some rules are long because the CR is. A file that is much longer
than its CR text is a warning sign, not an error: usually something specific is in it, or a word is
missing. Whoever writes it says in the report what made it long.
**Agents don't review each other's rules.** The user does.

## The converted rules today, and the words they use

Cite these files; their signatures are the example, not a sketch to copy by hand.

| Rule | File | Receives | Returns |
|---|---|---|---|
| 119.3 life | `plugins/magic/rules/__comprehensive_rules__/r119_3_life.rs` | none | `RuleList` |
| 120.3c damage to a planeswalker | `plugins/magic/rules/__comprehensive_rules__/r120_3c_damage_to_a_planeswalker.rs` | `(&Game, DealDamage)` | `Outcome` |
| 507.1 defending player | `plugins/magic/rules/__comprehensive_rules__/r507_1_choose_defending_player.rs` | `&Game` | `Result<Outcome, Waiting>` |
| 701.17a mill | `plugins/magic/rules/__comprehensive_rules__/r701_17a_mill.rs` | `Mill` | `Outcome` |
| 701.26a tap | `plugins/magic/rules/__comprehensive_rules__/r701_26a_tap.rs` | `Tap` | `Outcome` |
| 701.26b untap | `plugins/magic/rules/__comprehensive_rules__/r701_26b_untap.rs` | `Untap` | `Outcome` |
| 704.5a zero life | `plugins/magic/rules/__comprehensive_rules__/r704_5a_zero_life.rs` | `&Game` | `Outcome` |
| 704.5c poison | `plugins/magic/rules/__comprehensive_rules__/r704_5c_poison.rs` | `&Game` | `Outcome` |
| 704.5f zero toughness | `plugins/magic/rules/__comprehensive_rules__/r704_5f_zero_toughness.rs` | `&Game` | `Outcome` |
| 704.5i zero loyalty | `plugins/magic/rules/__comprehensive_rules__/r704_5i_zero_loyalty.rs` | `&Game` | `Outcome` |
| 704.5j legend rule | `plugins/magic/rules/__comprehensive_rules__/r704_5j_legend_rule.rs` | `&Game` | `Result<Outcome, Waiting>` |
| 704.5k world rule | `plugins/magic/rules/__comprehensive_rules__/r704_5k_world_rule.rs` | `&Game` | `Outcome` |

Words these rules use, all of which exist today (check before using any word a sketch names):
`WORLD` beside the other supertype constants (`plugins/magic/vocabulary/src/constants.rs`),
`newest()` and `except` on a group of objects (`plugins/magic/vocabulary/src/logic/all.rs`),
`becomes` with a `logic::State` (`plugins/magic/vocabulary/src/logic/state.rs`) and the state
constant `TAPPED` in `constants.rs` — the state word is the constant, never a Filter — and
`becomes(DEFENDING_PLAYER)` for the defending player (the same word card text uses).
Life goes through `player.life().decrease(amount)` / `.increase(amount)`
(`plugins/magic/vocabulary/src/logic/player_life.rs`); an object's counters go through
`object.counters(KIND).decrease(amount)`, carried out as `Attempt<RemoveCounters>`
(`plugins/magic/vocabulary/src/logic/object_counters.rs`), and loyalty is the
characteristic `loyalty()` beside `power()`/`toughness()`. A player question is `choose` on the player
(or on an optional player) asked with `game.ask(...)`; grouping is `group_by(...)`, and putting
objects somewhere is `put(...).into(...)`, or `.put_into(...)` after `game.each(..)`, with
`top(...).of(...)` for the top of a zone. `rules![..]` (`crates/plugin/src/rules.rs`) joins private
per-event functions in one rule file.

## Steps

**Rewritten, not translated.** The engine rules were written by many agents over time and never
reviewed as a whole; special cases were added to make tests pass. A conversion rewrites the rule
from its CR sentence with the points above; it does not translate the old body line by line.

Per family (rules that share words), and for a single simple rule the same steps shrink to fit:

1. **Read the CR first**, then the old code: the owning rule with its sub-rules, its definitions,
   the rules that change it (replacement, look back, layers, removal from combat) and the cards
   that interact with it (`verdigris-vocabulary` §3 step 1; `AGENTS.md` rule 11). Quote the exact
   sub-rule.
2. **Sort every special case** in the old code:
   | It is there because of | Then |
   |---|---|
   | a CR sentence | it stays, written as that sentence |
   | one card or keyword | it moves to that card's or keyword's own text or event |
   | a test, with no CR sentence behind it | it goes; if the test then fails, the CR decides which of the two is wrong |
   | nobody knows | a question for the user, with the test that covers it |

   A case that no test covers gets one BEFORE the rewrite.
3. **Write the new body** with words that exist. A missing word must be general: other rules or
   cards would use it too, it reads like the CR, it mixes with the others.
   `verdigris-vocabulary` §4 and §6 decide. A word that only this rule wants, an engine wrapper, or a
   parameter shape that does not compile today (point 5) is not written into the rule file: it is a
   missing word, shown to the user with its other future users named.
4. **The user sees the whole family** before it is built: old and new body, the special cases and
   where each went, new words. A word the user dislikes is changed in the keywords too, not only here.
5. **Build and land** (next section): the rule moves to `plugins/magic/rules`; the old file and the
   helpers only it used are deleted. All existing tests pass, none weakened.
6. A difference from the CR that stays is recorded as `AGENTS.md` rule 12 says: an ignored test for
   the real scenario where one can reach it, the difference in the rule file's `# Notes` quoting the
   CR words it misses, and a line in the report.

## From old file to landed

Done for every converted rule so far, in this order. One rule at a time; several rules in one job
follow the same list once per rule.

1. **Create the rule file** `plugins/magic/rules/__comprehensive_rules__/r<num>[_<letter>]_<slug>.rs`.
   Its doc comment quotes the CR text exactly (`scripts/check-quotes.py` checks it). It holds exactly
   one `pub fn` named after the file stem, returning `Outcome` or `Result<Outcome, Waiting>` as its
   shape needs; private helpers of this rule may sit in the same file (119.3 has two). An
   `Outcome`-returning fn carries `#[must_use]`; a `Result<Outcome, Waiting>` one does not need
   it. Imports are
   the engine prelude (`use magic_engine::prelude::*;`) plus `verdigris_plugin::Events` /
   `Waiting` when the shape needs them. Tests stay in the file under `#[cfg(test)]`, named for the
   behaviour they check, driven through `MockGame` (`verdigris-testing`): the old tests move with
   the file, unchanged apart from imports — the old `crate::testing::*`, `crate::{BATTLEFIELD,
   HAND}` and `crate::mana` become `verdigris_rule_engine::testing::*` and its siblings (the
   crate is a dev-dependency of `magic-rules`), as in `r704_5k_world_rule.rs`.
2. **Declare it** in `plugins/magic/rules/__comprehensive_rules__/mod.rs` (`pub mod r…;`, in the
   file's existing order).
3. **Delete the old file** `crates/rule-engine/__comprehensive_rules__/r….rs` and its `pub mod` line
   in `crates/rule-engine/__comprehensive_rules__/mod.rs`. Delete helpers only the old file used
   (grep the old name and each helper: in code, in `.opencode/skills`, in docs); a helper another
   file still uses stays.
4. **Add the WASM line** in `plugins/magic/rules-wasm/src/lib.rs`, inside the one `wasm_rules!`
   invocation: `"<CR id>" => magic_rules::comprehensive_rules::r…::r…,`. The id is a string literal
   next to the path (the guest file is the only table). No `.wasm` file is committed and none is
   built by hand: `just tp` depends on the justfile's `_wasm` recipe, which builds every guest
   before the tests.
5. **Register it natively in the engine**, where the old registration was: change the path to the
   `magic_rules::comprehensive_rules::…` fn and keep the same wrapper, schedule set and arguments
   the old registration had. Which wrapper matches the shape is visible in the rules that landed:
   a per-event rule goes through `event_rule(...)` with its carry-out pipe (mill in
   `crates/rule-engine/mtds/rules_plugin/resolution_actions_pipeline.rs`, untap in
   `crates/rule-engine/src/plugins/__bevy_systems__/untap_system.rs`); a `RuleList` life rule through
   `life_rule(...)` in the same pipeline file; a state-based `&Game` rule through `game_rule(...)`
   in `crates/rule-engine/mtds/rules_plugin/add_state_based_systems.rs`; a step-started `&Game` rule
   through `step_rule(...)` in `crates/rule-engine/mtds/rules_plugin/add_step_started_systems.rs`;
   a `(&Game, E)` rule through `game_and_events_rule(...)` beside `game_rule(...)` (120.3c in
   `crates/rule-engine/mtds/rules_plugin/resolution_setup_pipeline.rs`), which reads the events
   from `Resolve<E>` and writes no `Did<E>` of its own.
   Do not invent a new registration site or a new wrapper for a conversion.
6. **Test it from WASM**: the rule file keeps (or gains) a test that replaces the rule with the
   built guest — `MockGame::builder().plugins(&[wasm_plugin])` with `replace_with_wasm("<CR id>",
   &wasm_guest_bytes("magic_rules_wasm").unwrap(), 1_000_000)` — repeats the smallest native
   scenario, asserts `game.plugin_error()` is `None` naming the CR id (a guest that fails to load
   must not pass as a native win), and asserts the same behaviour natively tested (see the
   `…_from_wasm` test in each converted rule file). A converted rule without this test
   is not done, however well the native test reads.
7. **Check and land** as `AGENTS.md` "How to iterate" and the worker rules say: `cargo fmt`, then
   `just lint` and `just clippy` until clean, `scripts/check-quotes.py` on the changed rules, and
   `just tp <pkg>` once per changed package (`magic-rules` for the rule, `verdigris-rule-engine`
   for its registration and the deleted file) — that build also builds the WASM guest by itself.
   Add the job's branch note (`docs/branch-notes/<branch>/<YYYY-MM-DD>-<job>.md`), naming every edit
   outside the rule's home area and every change to a type another crate reads.

## Common mistakes

- Translating the old system body into a plain function, special cases included. Sort them first
  (step 2); a guard with no CR sentence goes.
- Writing `Query` / `Commands` / `MessageReader` / `MessageWriter` in the converted file, or copying
  that shape from a rule still in the engine. That shape is the engine wrapper's, outside the file.
- Naming a specific combination (`legendary_permanents()`, a helper for this rule's topic) instead of
  mixing general words with `&`, `|`, `!`.
- Using a word from an old sketch that does not exist: a Filter where `becomes` wants a `State`
  (`becomes(!TAPPED)`, not a filter), or a state constant under a name another word already owns.
  Grep the word before writing it.
- Inventing a rule-local helper, a new parameter shape, or a new registration site for a missing
  word. The missing word is general, lives with its kin, and is shown to the user first.
- Moving the file but leaving the old `pub mod`, the old registration, or a helper only it used;
  or adding the `wasm_rules!` line with no test that runs the rule from WASM.
- Committing a built `.wasm`, or building the guest by hand before `just tp`. The test command
  builds it.
- Recording a remaining CR difference in a chat message or a report only. It goes in an ignored
  test where one can reach the case, in the rule file's `# Notes`, and in the report (step 6).

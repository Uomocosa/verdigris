# verdigris-rule-engine

**Goal: enforce the MTG Comprehensive Rules headlessly: each rule is one Bevy system in `__rules__/`, and every rule is proven by `MockGame` tests.**

One rule file per Comprehensive Rule, with the CR text quoted in its system's doc comment.
The engine reads world state and writes messages, choices and components.

## Legality (Datalog)

Translates verdigris game legality into Datalog and checks the answers against the real rule engine.

### Goal

The legality module is the legality answer for verdigris:
"may this player do this, and if not, why?"
Base restrictions are hand-written Datalog rules loaded as data (`__legality_rules__/`); card text
(`Restrict`/`Allow`/`AsThough` changes) is still translated from the rule engine's own
`rules::Condition`s. The end goal: the rule engine asks the legality module (through a
`Legality` trait the rule engine defines) instead of its own one-step legality checks; the same
evaluation also answers "all legal actions" at once for UI highlights and bot/AI move lists.
Ordering (the stack, replacement effects, triggers, layers) stays in the rule engine.

### Current layout

- `crates/rule-engine/__legality_rules__/`: one CR rule per file, named `r<num>_<slug>.rs`;
  each `pub fn <stem>() -> Vec<frogmyr::Rule>` is built with `frogmyr::rules![...]`. Today:
  Play (305.1/305.2/305.3, 8 restrictions), Cast (601.2a, 5), Attack (508.1a, 4),
  DeclareBlocker (509.1a, 3). Keywords stay translated from `__keywords__/`; card text
  (Crucible, Leyline, must-attack/block grants) still translates.
- `legality::relations`: the one schema (`relations!`): state relations plus the unified
  `candidate(Sym, Value, Value)` / `waived` / `added` / `violates` carriers and `holds_0..63`.
- `legality::Candidate`: one candidate tuple per event, built from `Event::args()`
  (`from_event` / `into_event` / `values`); the event symbol in facts is `E::ID.0`.
- `legality::DatalogLegality`: the one entry point. `project_facts(answers, viewer)`
  projects the visible ECS state once (objects, zones, owners, card types after layers,
  players, priority, active player, step, empty stack, land plays, `has` facts, per-event
  waivers and card-side additions); `build_program(answers, event)` joins the registry
  rules for the event with the translated card text and the card-side veto;
  `legality(answers, event, viewer)` reads the derived `violates` facts back as
  `rules::Legality`.

```prolog
violates("305.1/play", C, P, "305.1/land-card")
    <- candidate("305.1/play", C, P), !card_type(C, "Land"),
                                                   !waived("305.1/play", C, P, "305.1/land-card").
```

Restriction ids are per-file `&str` constants mirroring the `events::<event>::` ids; the
sync tests in `build_program` pin the hand-written `violates` heads to `E::restrictions()`
per event, so either side drifts red.

### The oracle

Tests replay the real `MockGame` scenarios and compare the legality module against
`rules::Rules::legality` for every visible card of the priority player (52 oracle tests in
`__methods__/datalog_legality/legality.rs`), plus 4 sync tests pinning registry coverage.
`check_datalog_legality_agrees` runs the comparison after every `MockGame::act`; `play`
fails the test on the first disagreement.

### Next

Legal actions and target candidates (`legal_actions`, `Candidates::Matching`), each with its
own oracle.

### Temporary — must be resolved before merging to main

What is still done in Rust instead of Datalog today:

- Card `Restrict` conditions are translated per queried event: `build_program` takes
  `answers` and the event, and `DatalogLegality::card_restriction_rules`
  (`crates/rule-engine/__methods__/datalog_legality/card_restriction_rules.rs`) turns every
  `Restrict` from `holder_changes` into a `violates` rule from the bound condition, the same
  shape as the hand-written registry rules. Waivers for card ids are derived in Datalog too:
  the registry calls `waiver_rules` for each base restriction that is `!unwaivable`.
- Still Rust: a card condition the translator rejects (`Untranslatable`, `TooManyConditions`)
  falls back to an `added` fact from `pair_facts_for` (`translatable_restriction` gates it, so
  a translatable condition never double-reports). No current test card hits the fallback:
  every `Restrict` on the four Datalog events translates (flying `702.9b/blockers`, defender
  `702.3b/defender`, Timid Field, Sky Court); the other card `Restrict`s target events with no
  Datalog program (hexproof, indestructible, Silent Arbiter on `DeclareAttackers`, Frozen Relic
  on `Untap`, Platinum Angel on win/lose). `Count`/`ArgAmount` are pre-folded by `bind(event)`
  in Rust before translation.
- `Allow` whens / `AsThough` are derived in Datalog per queried event:
  `DatalogLegality::waiver_rules`
  (`crates/rule-engine/__methods__/datalog_legality/waiver_rules.rs`) turns every `AsThough`
  for a `Restriction(id)` into `waived(ev, C, P, id) :- candidate`, and every `Allow` whose
  bound `when` translates into `waived(ev, C, P, id) :- candidate, root`. Still Rust: an
  `Allow` whose `when` the translator rejects (`Untranslatable`, `TooManyConditions`) falls
  back to a `waived` fact from `pair_facts_for` when `DatalogLegality::untranslated_waiver`
  (same folder) finds the `when` holds; no current oracle card hits that fallback. The
  card-side `added` veto rule carries `not waived(ev, C, P, I)`, so an untranslatable
  restriction never double-reports when a waiver holds; `added` facts carry no unwaivable
  flag because none is needed — waiver rules and `waived` facts are never produced for
  `unwaivable` ids, so the guard is vacuous for them.
- Legality is still reached through the rule engine's own `Rules::legality`, not through a
  `Legality` trait the rule engine defines: `DatalogLegality::legality`
  (`crates/rule-engine/__methods__/datalog_legality/legality.rs`) takes `&rules::Rules`
  directly, and there is no `Legality` trait anywhere in the rule engine.
- Tests compare against that Rust oracle: the 52 oracle tests read the expected answer from
  `answers.legality(..)` and assert the legality module agrees, so a divergence in the shared
  Rust evaluation would move both sides together.

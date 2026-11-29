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
  DeclareBlocker (509.1a, 3), BecomeTarget (601.2c, no base restrictions: only the
  player-target candidate rule, since targets can be players without object facts),
  Discard (701.9a, no base restrictions: only the player-source candidate rule, since
  the discard source is the affected player without an object fact).
  Keywords stay translated from `__keywords__/`; card text
  (Crucible, Leyline, must-attack/block grants) is compiled once into the `Ruleset`.
- `legality::relations`: the one schema (`relations!`): state relations plus the unified
  `candidate(Sym, Value, Value)` / `waived` / `added` / `violates` carriers, `holds_0..63`,
  and `source` / `controller` / `opponent`; `color(Entity, Sym)` carries one fact per
  color of an object (none for a colorless object, CR 105.2c).
- `legality::Ruleset`: one compiled program per game, held as a component singleton.
  The base (candidate rule, hand-written registry rules, card-side veto) is built once;
  a `Cleanup` system (`legality::bevy_systems::compile_rules`) compiles every
  `Restrict`/`Allow`/`AsThough` change into source-bound fragments
  (`legality::CompiledCardRules`, via `compile_card`) keyed by the carrying entity,
  with `holds_*` indices remapped per assembly. Each fragment binds its source as a
  constant, so one card's rule never fires for another card's pair.
- `legality::Candidate`: one candidate tuple per event, built from `Event::args()`
  (`from_event` / `into_event` / `values`); the event symbol in facts is `E::ID.0`.
- `legality::DatalogLegality`: the one entry point. `project_facts(answers, viewer)`
  projects the visible ECS state once (objects, zones, owners, controllers, card types
  after layers, players, priority, active player, step, empty stack, land plays, `has`
  facts, per-event waivers and card-side additions, `source` facts for compiled
  entries, `opponent` pairs); `build_program(answers, event)` serves the cached
  program once the compile system has run and translates per query only before the
  first revision; `legality(answers, event, viewer)` reads the derived `violates`
  facts back as `rules::Legality`. `build_all_program(answers)` assembles all four event
  programs with one shared `holds_N` offset; `legal_actions(answers, viewer)` evaluates it
  once over one `project_facts` and reads every `candidate` row back as the existing
  `actions::LegalActions` (actions plus attacker/block previews).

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
fails the test on the first disagreement. `check_datalog_legal_actions_agree` runs after
every act too and compares the full `LegalActions` resource; while a `Pick` is pending it
compares the `Choose` previews against `DatalogLegality::pick_candidates` mapped the same
way (an untranslatable filter is an explicit `TranslationError` disagreement, never a skip).

### Next

Pending `Pick` answers: `DatalogLegality::pick_candidates` answers `Candidates::Matching`
with `CandidateCheck::None` from one pick-program evaluation over `project_facts`
(`pick_candidate` facts plus a `pick_match` filter rule and a `pick/not-matching`
`violates` rule), `CandidateCheck::BecomeTarget` from the same evaluation plus the
BecomeTarget base rules and the translated card restrictions (hexproof) compiled per
pick pair with one shared `holds_N` budget, and `CandidateCheck::Discard` from the
same evaluation plus the Discard base rules and the translated card restrictions
(cant-discard) compiled per pick pair the same way. The pick filter translator covers
`True`, the four `Has` components (`Creature`/`OnBattlefield`/`Tapped`/`SummoningSick`),
`HasKeyword`, `Characteristic`, `CardType`, `Color`, `Has(Player)`, `Is`/`Not(Is)` of a
groundable source, `InZone` of a groundable holder, `Spell`, and `ControlledBy`
(`You`/`Opponents`/`All`, players via `player`+`opponent` facts, objects via
`controller`+`opponent` facts); anything else is an explicit `TranslationError`, never
a silent wrong answer. `Candidates::Fixed` is pinned through the same `Choose` mapping
(the Datalog side returns the Rust answer, so the check pins the mapping, not a model);
`ORDER_TRIGGERS` keeps the Rust answer (no Datalog model of trigger ordering). A
pending `Pick` in `legal_actions` still yields `LegalActions::default()` because
priority is suspended and the module has no access to `actions::PendingChoice`.

### Temporary — must be resolved before merging to main

What is still done in Rust instead of Datalog today:

- Still Rust: a card condition the translator rejects (`Untranslatable`, `TooManyConditions`)
  falls back to an `added` fact from `pair_facts_for` (`translatable_restriction` gates it, so
  a translatable condition never double-reports). No current test card hits the fallback:
  every `Restrict` on the four Datalog events translates (flying `702.9b/blockers`, defender
  `702.3b/defender`, Timid Field, Sky Court); the other card `Restrict`s target events with no
  Datalog program (hexproof, indestructible, Silent Arbiter on `DeclareAttackers`, Frozen Relic
  on `Untap`, Platinum Angel on win/lose). `Count`/`ArgAmount` are pre-folded by the
  compile-time `bind_legality_shape` mirror of `bind(event)` before translation.
- Still Rust: an `Allow` whose `when` the translator rejects (`Untranslatable`,
  `TooManyConditions`) falls back to a `waived` fact from `pair_facts_for` when
  `DatalogLegality::untranslated_waiver` (same folder) finds the `when` holds; no current
  oracle card hits that fallback. The card-side `added` veto rule carries
  `not waived(ev, C, P, I)`, so an untranslatable restriction never double-reports when a
  waiver holds; `added` facts carry no unwaivable flag because none is needed — waiver
  rules and `waived` facts are never produced for `unwaivable` ids, so the guard is vacuous
  for them.
- Before the compile system has run (revision 0, e.g. a world read with no update yet),
  `build_program` translates per query exactly as before; once compiled, the cached
  program takes over and per-query translation stops.
- Legality is still reached through the rule engine's own `Rules::legality`, not through a
  `Legality` trait the rule engine defines: `DatalogLegality::legality`
  (`crates/rule-engine/__methods__/datalog_legality/legality.rs`) takes `&rules::Rules`
  directly, and there is no `Legality` trait anywhere in the rule engine.
- Tests compare against that Rust oracle: the 52 oracle tests read the expected answer from
  `answers.legality(..)` and assert the legality module agrees, so a divergence in the shared
  Rust evaluation would move both sides together.

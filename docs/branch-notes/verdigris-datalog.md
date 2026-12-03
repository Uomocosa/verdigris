# verdigris-datalog

## 2026-12-03 — R1: `TriggeredAbilityOnStack` is `AbilityOnStack`

### Agreed with the user
- Editing job from the orchestrator: user-approved mechanical rename of `stack::TriggeredAbilityOnStack` to `stack::AbilityOnStack` ahead of activated abilities using the same on-stack instance type (CR 113.1/113.3). Commits and pushes authorised; no behaviour change, no test added (refactor, AGENTS rule 6).

### Changed
- `refactor(rule-engine): TriggeredAbilityOnStack is AbilityOnStack` (this commit) — 21 occurrences in 15 tracked files under `crates/rule-engine/` renamed; `git grep 'TriggeredAbilityOnStack' -- 'crates/**' '.opencode/**'` is empty afterwards. The type stays in the linter-mandated `__basic__/components.rs` container (`crates/rule-engine/src/stack/__basic__/components.rs:25`): there was no dedicated file to rename and no `__methods__/triggered_ability_on_stack/` dir, so `just sync-methods` was not needed (LELE020 `container_placement` forbids moving a behaviour-free type out of `__basic__/`).
- CR 113.3b, 113.3c and 602.2a were quoted verbatim in the `# See also` of `crates/rule-engine/__rules__/r603_3_triggers_on_stack.rs` next to its existing verbatim 603.3 quote: a `///` doc comment on the type in `src/stack/__basic__/components.rs` is a LELECORE015 error (23 diagnostics on the attempted edit), and VRDG003 names `# See also` as the place for cross-references. `git grep 'TriggeredAbilityOnStack' -- '.opencode/**'` found no skill mentions.
- Gates: `just check-crate verdigris-rule-engine`, `just lint`, `just fmt`, full `just t` (1570 passed, 22 skipped; slowest 9.3 s) all green. "lele.toml relaxes rules" banner unchanged (8 entries). `cargo fmt --all` rewrapped two lines in `__methods__/rules/resolve.rs` and sorted one `pub use` in `src/stack/mod.rs` because the shorter name changes rustfmt's layout.

### Touched outside the home area
- 15 files under `crates/rule-engine/` (six `__methods__/`, six `__rules__/`, three `src/stack/`) — `verdigris-rule-engine`'s home area, edited under this job's leash. No fixtures, vocabulary, parser or config changed.
- `docs/branch-notes/verdigris-datalog.md` — this entry. Older entries keep the old name as a historical record.

### Heads-up for other branches
- `stack::AbilityOnStack` is the public path for the on-stack instance component; callers in other branches using `stack::TriggeredAbilityOnStack` must rename. Its four fields and all rule systems are unchanged, so no behaviour or system-count assertion moves.

## 2026-12-03 — C1c: 608.2b re-check for triggered abilities

### Agreed with the user
- Editing job from the orchestrator: extend 608.2b to re-check a triggered ability's chosen target(s) at resolution (CR applies to "the spell or ability"), and check whether any fixture now reaches 603.3d's no-legal-choice branch. Commits and pushes authorised; no stop-rule condition arose (no vocabulary, parser, config or new fixture change).
- CR quoted verbatim from `docs/MagicCompRules-20250919.txt:2774` in the existing system doc comment; 603.3d at `:2575`.
- Red first: `trigger_fizzles_when_its_target_gains_hexproof_in_response` failed with `left: 2, right: 0` (Perilous Myr's trigger still dealt 2 to a hexproofed Grizzly Bears) on unchanged engine code, then passed after the fix.

### Changed
- `fix(rule-engine): abilities with illegal targets don't resolve (608.2b)` (this commit) — `crates/rule-engine/__rules__/r608_2b_illegal_targets.rs` now queries `TriggeredAbilityOnStack` instances alongside spells; when a chosen target is no longer legal it despawns the instance (no effect at all), while spell fizzle still moves the card to its owner's graveyard. Internal `.get` targets (`THIS.get`, `THAT_CREATURE.get`, e.g. Exalted) carry an `Effect.target` but no `ChosenTarget`, so they are skipped — found by the full suite when Exalted stopped pumping (expected 4/4, got 2/2). LKI for a departed source is already supplied by `Rules::characteristics` through `zones::LastKnown` (`__methods__/rules/characteristics.rs:9-15`).
- Gates: `just check-crate verdigris-rule-engine`, `just fmt`, full `just t` (1564 passed, 24 skipped; slowest 9.4 s) all green. "lele.toml relaxes rules" banner unchanged (8 entries).
- 603.3d's ignored `trigger_with_no_legal_target_is_removed_from_the_stack` stays ignored: the only targeted triggers are Perilous Myr and Goblin Arsonist (both `target(1, any_target())`, which always includes the controller), and hexproof never blocks a controller targeting themself (`r601_2c_targets.rs:720`). No creature-only targeted trigger fixture exists.

### Touched outside the home area
- `crates/rule-engine/__rules__/r608_2b_illegal_targets.rs` — a rule system owned by `verdigris-rule-engine`, edited under this job's leash.
- `docs/branch-notes/verdigris-datalog.md` — this entry. No fixtures, vocabulary or config changed.

### Heads-up for other branches
- `r608_2b` now reads `stack::TriggeredAbilityOnStack` in the same system; the one-system-per-file shape and its registration are unchanged, so no system-count assertion moves. A future multi-target ability needs more than one `ChosenTarget` before the CR's partial-illegality rule can be modelled; today only one target per instance is stored, so "all targets illegal" means that one target.
- The no-legal-choice branch of 603.3d remains unproven until a creature-only targeted trigger exists; the ignored test marks it.

## 2026-12-03 — B0 follow-up: per-card draw replacements (121.2a, 616.1g)

### Agreed with the user
- Orchestrator follow-up: the `# Notes` CR gap from the previous commit was a deviation and had to be fixed. Order required: number-referencing replacements on the instruction first (121.2a), then split, then per-card replacements on each individual draw (614.5, 616.1g).

### Changed
- `fix: per-card draw replacements apply to each draw of a multi-card instruction (121.2a)` (this commit) — the r614 pipeline offers a multi-card draw instruction only to replacements whose `when` reads `Draw::AMOUNT` or whose result uses `Amount::FromArg(Draw::AMOUNT)` (private helpers in the rule file; no new public name, no fixture change), then splits it and offers each one-card draw to the remaining replacements in the same frame. Divination with one Thought Reflection now draws 4, with two it draws 8; Test Painful Lessons still replaces the whole draw-2 instruction. Two new r614 tests; `r121_1_r121_2_draw.rs` `# Notes` updated. Gates: `just check-crate` (both crates), `just fmt`, full `just t` (1541 passed, 22 skipped; slowest 8.6 s) all green.

### Touched outside the home area
- `crates/rule-engine/__rules__/r614_1a_r614_5_r616_1_replacement_effects.rs`, `crates/rule-engine/__rules__/r121_1_r121_2_draw.rs`, `docs/branch-notes/verdigris-datalog.md`. Parser and vocabulary: no code changes.

### Heads-up for other branches
- Replacement detection is structural in the r614 rule file: a future replacement that refers to the number only through an unlisted `Condition`/`EventTemplate` shape would need a new arm in `condition_refers_to_amount` / `template_refers_to_amount`.

## 2026-12-03 — B0: individual card draws (121.2); Thought Reflection draws two

### Agreed with the user
- Editing job from the orchestrator: CR 121.2 makes an instruction to draw N be N individual card draws; Thought Reflection becomes the printed "If you would draw a card, draw two cards instead" (one `Amount::Fixed(2)` template, not two doubled draws). Ownership lifted; commits and pushes allowed.
- Design decided with evidence from the CR text: option (a), keep `Draw.amount` and split the instruction into one-card draws in the pipeline, instead of adding a separate instruction event (option b). 121.2a ("modification occurs before considering any of the individual card draws") means number-referencing replacements see the intact instruction first; the pipeline splits only what survives them. A replacement's own multi-card result is split as it is announced, before other replacements see it, which is what makes two Thought Reflections draw four (614.5, 616.1g). No `EventTemplate` removal or parser work in this job.
- Red first: changing only the fixture to the printed words made `two_thought_reflections_draw_four_cards_from_one_draw_step_draw` fail with `left: 2, right: 4` at `r614_1a_r614_5_r616_1_replacement_effects.rs:254`.

### Changed
- `fix: draws are individual card draws (121.2); Thought Reflection draws two` (this commit) — `vocabulary::events::Draw` now implements `Event::individual_events` (one `Draw{amount:1}` per card); the `r614` pipeline writes one `Resolve<Draw>` per surviving individual event and `AnyEvent::announce_event` splits replacement announcements the same way (delegate body in `__methods__/any_event/announce_event.rs`); `r121_1_r121_2_draw` performs each draw, writes one `Did<Draw>` per card, and quotes 121.2a/121.2c. Divination's existing test now also asserts two individual `Did<Draw>` history rows with amount 1. Two `announce_with_applied` tests were updated from one amount-2 event to two amount-1 events. Gates: `just check-crate vocabulary`, `just check-crate verdigris-rule-engine`, `just fmt`, and full `just t` (1539 passed, 22 skipped; slowest test 8.6 s) all green.

### Touched outside the home area
- `crates/vocabulary/src/logic/event.rs`, `src/events/draw.rs`, `src/testing/__fixtures__/cards/thought_reflection.rs` — shared bottom layer; additive except the fixture, which now matches the printed Oracle text.
- `crates/rule-engine/__rules__/r121_1_r121_2_draw.rs`, `__rules__/r614_1a_r614_5_r616_1_replacement_effects.rs`, `src/rules/any_event.rs`, `src/rules/__traits__/then_announce_ext.rs`, `__methods__/mod.rs`, `__methods__/any_event/{mod.rs,announce_event.rs}` — pipeline, draw performer and two test expectations.
- `docs/branch-notes/verdigris-datalog.md` — this entry.
- Parser: no changes needed; no mechanical compile fixes were required there.

### Heads-up for other branches
- `vocabulary::logic::event::Event` has a new default method `individual_events(&self) -> Vec<Self>`; other events return one event, `Draw` returns `amount` one-card draws. Any new event that is an instruction for several objects should override it.
- `Did<Draw>` is now written once per card by `r121_1_r121_2_draw`; triggers and game history see individual card draws. Consumers of `ReplacedAttempt<Draw>` for a replacement result now see several `amount: 1` messages instead of one `amount: N`.
- Known CR gap recorded in `r121_1_r121_2_draw.rs` `# Notes`: a replacement that does not refer to the number still replaces a direct multi-card instruction once (Thought Reflection + "draw two cards" gives two, not four), because individual draws of a direct instruction are not offered to further replacements. Fixing it needs a second announcement pass.


### Agreed with the user
- Editing job from the orchestrator: add `horsemanship` (CR 702.31) to `vocabulary`, wire it wherever flying/shadow are wired, add a red-first test that proves a block is rejected in a real game, run the gate, and make one commit on `verdigris-datalog`.
- Leash and stop rule were in `.local-run/orchestrator/2026-12-02-keyword-feasibility/worker-env.md`. No stop-rule condition arose: the keyword needs no new logic/terms variant, no new engine concept, no rule/config change, and follows the CR exactly (702.31b is flying minus reach).

### Changed
- `feat(vocabulary): 702.31b horsemanship` (this commit) — new keyword file `crates/vocabulary/src/keywords/r702_31b_horsemanship.rs` (`THIS.cant_be(blocked()).except_by(creatures().with(ID)).per(BLOCKERS)`), registration in `keywords/mod.rs`, `card_text/keywords.rs`, `card_text/mod.rs`, `terms/keyword_all.rs`; real reference card `WEI_ELITE_COMPANIONS` (Portal Three Kingdoms, printed Oracle text) in the shared vocabulary fixtures; red-first real-game test in `__rules__/r509_1a_declare_blockers.rs`, definition test in `__legality_rules__/keyword_abilities_tests.rs`, and one more assertion in `keyword_restriction_ids.rs::test_usage`. The real-game test first failed with `702.9b/blockers` (flyer stand-in) instead of `702.31b/blockers`; all 1070 vocabulary + rule-engine tests pass after the keyword was added.

### Touched outside the home area
- `crates/vocabulary/src/**` — shared bottom data layer, no branch owns it; all edits are additive (keyword file, aliases, `ALL`, reference card and its re-exports).
- `crates/rule-engine/__rules__/r509_1a_declare_blockers.rs` — test added to the CR 509.1a file.
- `crates/rule-engine/__legality_rules__/keyword_abilities_tests.rs` — definition test added.
- `crates/rule-engine/__methods__/rule_registry/keyword_restriction_ids.rs` — assertion added; no production change needed because the ID set is derived from `terms::ALL`.
- `docs/branch-notes/verdigris-datalog.md` — this entry.
- No new fixture card under `crates/rule-engine/src/testing/__fixtures__/cards/`: the test uses the shared vocabulary reference card through `testing::Card::from_reference`, because the rule-engine fixture re-export chain (`src/testing/mod.rs`, `src/testing/__fixtures__/mod.rs`) is outside this job's leash.

### Heads-up for other branches
- `vocabulary::terms::ALL` now includes `card_text::horsemanship`; every consumer of `ALL` (rule registry, restriction-ID set, keyword target checks) picks it up automatically.
- `vocabulary::keywords::horsemanship::{ID, BLOCKERS}` and `vocabulary::card_text::horsemanship()` are available. `crates/rule-engine/src/keywords/mod.rs` and `src/prelude/mod.rs` were NOT edited (outside the leash), so rule-engine code must use the fully qualified vocabulary path until that branch adds the re-export.
- `vocabulary::testing::WEI_ELITE_COMPANIONS` is a new shared reference card (Wei Elite Companions, {4}{B}, 3/3, Human Soldier, horsemanship). The parser's GREEN list and oracle JSON were not touched.

## 2026-12-02

### Agreed with the user
- Editing job from the orchestrator: add `fear` (CR 702.36) to `vocabulary`, wire it wherever flying/shadow are wired, add a red-first test that proves the blocking rule works in a real game, run the gate, and make one commit on `verdigris-datalog`.
- Syntax decided with the user: `EventRule`/`THIS.as_::<E>` is deprecated and was not used. Fear uses the rules-wording builder `THIS.cant_be(blocked()).except_by(...).per(...)`.
- Filter design decided with the user: `.by`/`.except_by` now accept a general `logic::Filter` through one new `logic::RestrictionFilter::Matching(logic::Filter)` variant and `impl From<logic::Filter> for logic::RestrictionFilter`; no per-quality builder methods were added to `CreatureFilter`.
- No stop-rule condition arose: no new terms variant or engine concept beyond the allowed `RestrictionFilter` growth, no rule/config change, and the behaviour is exactly CR 702.36b. The feasibility report's `EventRule` sketch was treated as a hint only and rejected in favour of the decided syntax.

### Changed
- `feat(vocabulary): 702.36b fear` (this commit) — new keyword file `crates/vocabulary/src/keywords/r702_36b_fear.rs` (`THIS.cant_be(blocked()).except_by(creature() & (artifact() | black())).per(BLOCKERS)`), registration in `keywords/mod.rs`, `card_text/keywords.rs`, `card_text/mod.rs`, `terms/keyword_all.rs`; new general filter arm in `logic/restriction_filter.rs` (plus `card_text::artifact()`/`black()` filter helpers); real reference card `RAZORTOOTH_RATS` (Razortooth Rats, {2}{B}, 2/1, Creature — Rat, Fear) in the shared vocabulary fixtures; red-first real-game test in `__rules__/r509_1a_declare_blockers.rs`, definition test in `__legality_rules__/keyword_abilities_tests.rs`, condition assertion in `restriction_filter.rs::test_usage`, and one more assertion in `keyword_restriction_ids.rs::test_usage`. The real-game test first failed with `last_rejection() == None` while the new filter arm was a placeholder that matched everything; all 1072 vocabulary + rule-engine tests pass with the real arm (2 skipped).

### Touched outside the home area
- `crates/vocabulary/src/**` — shared bottom data layer, no branch owns it; all edits are additive (keyword file and aliases, `RestrictionFilter` variant + `From`, two filter helpers, `ALL`, reference card and its re-exports).
- `crates/rule-engine/__rules__/r509_1a_declare_blockers.rs` — test added to the CR 509.1a file (leash-granted).
- `crates/rule-engine/__legality_rules__/keyword_abilities_tests.rs` — definition test added (leash-granted).
- `crates/rule-engine/__methods__/rule_registry/keyword_restriction_ids.rs` — assertion added; no production change needed because the ID set is derived from `terms::ALL`.
- `docs/branch-notes/verdigris-datalog.md` — this entry.
- No new fixture card under `crates/rule-engine/src/testing/__fixtures__/cards/`: the test uses the shared vocabulary reference card through `testing::Card::from_reference`, matching the horsemanship test.

### Heads-up for other branches
- `vocabulary::terms::ALL` now includes `card_text::fear`; every consumer of `ALL` (rule registry, restriction-ID set, keyword target checks) picks it up automatically.
- New public items: `vocabulary::keywords::r702_36b_fear` (+ alias `vocabulary::keywords::fear`), `r702_36b_fear::{ID, BLOCKERS}`, `vocabulary::card_text::{fear, artifact, black}`, `vocabulary::logic::RestrictionFilter::Matching`, `impl From<vocabulary::logic::Filter> for vocabulary::logic::RestrictionFilter`, and `vocabulary::testing::RAZORTOOTH_RATS`.
- `crates/rule-engine/src/keywords/mod.rs` and `src/prelude/mod.rs` were NOT edited (outside the leash), so rule-engine code must use the fully qualified `vocabulary::keywords::fear` path until that branch adds the re-export.
- `vocabulary::testing::RAZORTOOTH_RATS` is a new shared reference card (Razortooth Rats, {2}{B}, 2/1, Creature — Rat, fear). The parser's GREEN list and oracle JSON were not touched.

## 2026-12-02

### Agreed with the user
- Editing job from the orchestrator: add `intimidate` (CR 702.13) to `vocabulary`, wire it wherever flying/shadow are wired, add a red-first test that proves a block is rejected in a real game, run the gate, and make one commit on `verdigris-datalog`.
- Syntax decided with the user: `EventRule`/`THIS.as_::<E>` is deprecated and was not used. Intimidate uses the rules-wording builder `THIS.cant_be(blocked()).except_by(...).per(...)`; the feasibility report's `EventRule` sketch was treated as a hint only.
- Filter design decided with the user: general `logic::Filter` operands compose with `&` `|` `!`, through the existing `logic::RestrictionFilter::Matching` variant added for fear; no per-quality builder methods were added to `CreatureFilter`.
- Literal `THIS` (= `ArgRef::SourceOf(AbilityContext::SPELL_OR_ABILITY)`, `crates/vocabulary/src/terms/arg_ref.rs:23-25`) is not handled by the legality translators (`__methods__/datalog_legality/translate_condition.rs:59-83`, `translate_holds.rs:66-83`). The filter therefore names the event subject `events::DeclareBlocker::ATTACKER` — the creature with intimidate — using existing pieces only. No new terms variant or engine concept, no rule/config change, and the behaviour is exactly CR 702.13b.

### Changed
- `feat(vocabulary): 702.13b intimidate` (this commit) — new keyword file `crates/vocabulary/src/keywords/r702_13b_intimidate.rs` (`THIS.cant_be(blocked()).except_by(creature() & (artifact() | sharing_a_color_with(DeclareBlocker::ATTACKER))).per(BLOCKERS)`), registration in `keywords/mod.rs`, `card_text/keywords.rs`, `card_text/mod.rs`, `terms/keyword_all.rs`; general filter helper `sharing_a_color_with` (Any over the five colors, each `color(c)` on the filtered object and on the referenced object); real reference card `SPECTRAL_RIDER` (Spectral Rider, {W}{W}, 2/2, Spirit Knight, intimidate) in the shared vocabulary fixtures; red-first real-game test in `__rules__/r509_1a_declare_blockers.rs`, definition test in `__legality_rules__/keyword_abilities_tests.rs`, condition assertion in `restriction_filter.rs::test_usage` and `filter.rs::test_usage`, and one more assertion in `keyword_restriction_ids.rs::test_usage`. The real-game test first failed with `last_rejection() == None` while the keyword used a placeholder filter that let every creature block; after the real filter it passes, including the `LegalActions.blocks` Datalog assertion and `assert_legal_actions_agree()`. All 1074 vocabulary + rule-engine tests pass (2 skipped).

### Touched outside the home area
- `crates/vocabulary/src/**` — shared bottom data layer, no branch owns it; all edits are additive (keyword file and aliases, the `Filter` helper and card-text alias, `ALL`, reference card and its re-exports).
- `crates/rule-engine/__rules__/r509_1a_declare_blockers.rs` — test added to the CR 509.1a file (leash-granted).
- `crates/rule-engine/__legality_rules__/keyword_abilities_tests.rs` — definition test added (leash-granted).
- `crates/rule-engine/__methods__/rule_registry/keyword_restriction_ids.rs` — assertion added; no production change needed because the ID set is derived from `terms::ALL`.
- `docs/branch-notes/verdigris-datalog.md` — this entry.
- No new fixture card under `crates/rule-engine/src/testing/__fixtures__/cards/`: the test uses the shared vocabulary reference card through `testing::Card::from_reference`, matching the fear and horsemanship tests.

### Heads-up for other branches
- `vocabulary::terms::ALL` now includes `card_text::intimidate`; every consumer of `ALL` (rule registry, restriction-ID set, keyword target checks) picks it up automatically.
- New public items: `vocabulary::keywords::r702_13b_intimidate` (+ alias `vocabulary::keywords::intimidate`), `r702_13b_intimidate::{ID, BLOCKERS}`, `vocabulary::card_text::intimidate`, `vocabulary::card_text::sharing_a_color_with`, `vocabulary::logic::Filter::sharing_a_color_with`, and `vocabulary::testing::SPECTRAL_RIDER`.
- `crates/rule-engine/src/keywords/mod.rs` and `src/prelude/mod.rs` were NOT edited (outside the leash), so rule-engine code must use the fully qualified `vocabulary::keywords::intimidate` path until that branch adds the re-export.
- `vocabulary::testing::SPECTRAL_RIDER` is a new shared reference card (Spectral Rider, {W}{W}, 2/2, Creature — Spirit Knight, intimidate). The parser's GREEN list and oracle JSON were not touched.

## 2026-12-02 — keyword fns take the keyword's name

### Agreed with the user
- verdigris-style §9: a keyword file `r<cr>_<name>.rs` exports `pub fn <name>()`; its `ID` is private; callers write `flying()` / `flying().id`, never `flying::ID` or `r702_9b_flying()`.
- D1: keep the module alias (`pub use r702_9b_flying as flying;`) next to the fn re-export (`pub use r702_9b_flying::flying;`) so restriction IDs stay `keywords::flying::BLOCKERS`.

### Changed
- `refactor(vocabulary): keyword fns named after the keyword` — 21 keyword fns renamed, `ID` private, every `<kw>::ID` → `<kw>().id`, `card_text/keywords.rs` wrappers → one `pub use`, rule-engine `keywords/mod.rs` re-exports `vocabulary::keywords::{..}`. Tautological `x().id == x().id` asserts now compare with the literal `KeywordId`. Behaviour unchanged: 1511 tests pass.

### Touched outside the home area
- `crates/vocabulary/src/**`, `crates/rule-engine/**` call sites (mechanical rename only).

### Heads-up for other branches
- `vocabulary::keywords::r702_*()` fns and `keywords::<kw>::ID` are gone: call `keywords::<kw>()` / `.id`.

## 2026-12-02 — restrictions take a Filter; Datalog negation fix

### Agreed with the user
- verdigris-style §8 "Filter everywhere"; D2: the keyword filter is `with(keyword)` (`creature() & with(flying())`).

### Changed
- `refactor(vocabulary)!: restrictions take a Filter; fix negated filters in Datalog`:
  - New `card_text::with(impl Into<KeywordId>) -> Filter`. Flying, reach-check, shadow, horsemanship now `creature() & with(..)`. Deleted `card_text::CreatureFilter`, `card_text::creatures()`, `logic::CantCreatureRestriction`, `CantRestriction::creatures()`, `RestrictionFilter::{CreaturesWith, CreaturesWithout}` (only `OpponentControls` and `Matching(Filter)` remain).
  - **Bug fix (Datalog):** `!(filter).of(role)` was translated by negating each literal of a multi-literal condition and AND-ing them (`!(creature & (flying|reach))` became `!on_battlefield & !creature & !(flying|reach)`), and the helper rule fallback left the player var unbound. New `Condition::distribute_of` pushes `Of(role, ..)` through `All`/`Any`/`Not` before De Morgan in `Statement::to_datalog`; `not_to_datalog` negates directly only single-literal conditions, else one `holds` helper.
  - **Bug fix (Datalog):** `Condition::Color` was untranslatable in the vocabulary keyword path, so fear/intimidate restrictions never reached Datalog. Added `datalog::constants::COLOR` + `Symbols::color` + the `supported` arm.
  - Red first: new golden `fear_translation_forbids_every_blocker_that_is_not_an_artifact_or_black_creature` failed with "cannot translate Condition::Color". Golden flying/shadow/hexproof translations updated (same verdicts; hexproof now one helper instead of three). 1512 tests pass.

### Touched outside the home area
- `crates/vocabulary/**` (shared): removals listed above; `crates/rule-engine/__legality_rules__/*` tests.

### Heads-up for other branches
- `creatures().with(..)`, `.creatures().without(..)`, `CreatureFilter`, `CantCreatureRestriction` are gone: write `.by(creature() & !with(kw()))` / `.except_by(creature() & with(kw()))`.

## 2026-12-02 — THIS inside a restriction filter

### Agreed with the user
- D3: `sharing_a_color_with(THIS)` in a restriction means the event's own subject.

### Changed
- `feat(vocabulary): THIS in a restriction filter is the restricted object` — new `Condition::substitute_this(subject)` (pub(crate)), applied by `RestrictionFilter::Matching` so `THIS` becomes the event subject role; intimidate now reads `creature() & (artifact() | sharing_a_color_with(THIS))`. Same translated rules; 1513 tests pass.

### Touched outside the home area
- `crates/vocabulary/**` (shared, additive).

## 2026-12-02 — Subtype/Supertype in the vocabulary Datalog path

### Changed
- `feat(vocabulary): translate Subtype and Supertype to Datalog` — `datalog::constants::{SUBTYPE, SUPERTYPE}`, `Symbols::supertype`, `supported` arms (same relation names as the rule-engine translator). Red first: `supported::test_usage` asserted `None` before. Prepares landwalk (`land() & subtype(SWAMP)`).

## 2026-12-02 — count(Filter) and controls(Filter)

### Agreed with the user
- Landwalk decision B: `controls(filter)` is shorthand for `count(permanent() & controlled by X & filter).is(1 or more)`; one new concept (count over a Filter).

### Changed
- `feat(vocabulary): count(Filter) and ArgRef::controls` — `terms::Count` is now an enum (`Arg(ArgId)` | `Matching(Filter)`), `card_text::count(impl Into<Count>)`; new `Condition::CountOf(Box<Condition>, Comparison)`; engine eval counts every entity the filter matches (`rules/eval.rs`); vocabulary Datalog translates `1 or more` as a join over `Scope::fresh_var()` (frogmyr), other comparisons stay untranslatable for now (menace needs an aggregate). `ArgRef::controls(filter)`; `Filter::from_condition` (pub(crate)). 1515 tests pass.

### Touched outside the home area
- `crates/vocabulary/**` (shared), `crates/rule-engine/__methods__/rules/eval.rs` (new match arm + test asserts).

### Heads-up for other branches
- `terms::Count` changed from a tuple struct to an enum; `count(ArgId)` still works unchanged.

## 2026-12-02 — DEFENDING_PLAYER

### Agreed with the user
- Decision A: a general `DEFENDING_PLAYER` = the player the source creature is attacking (CR 506.2, multiplayer-correct), reusable by afflict/annihilator later.

### Changed
- `feat: DEFENDING_PLAYER, the player a creature is attacking`:
  - `terms::Attacking` now holds the attacked player (`Attacking(PlayerId)`, `Deref`); inserted by `r508_1k_becomes_attacking` from the Attack event.
  - New `ArgRef::DefendingPlayerOf(ArgId)` and `terms::arg_ref::DEFENDING_PLAYER` (of the ability's source). Engine `resolve` reads the creature's `Attacking` target (through a triggered ability's source). `substitute_this` turns `DEFENDING_PLAYER` into `DefendingPlayerOf(subject)` inside restrictions, also inside `PointsTo`/`Is`/`CountOf`.
  - Datalog: new fact `attacking_player(Attacker, Player)` (`has_facts`), and "controlled by the defending player of X" translates to `attacking_player(X, D), controller(C, D)`.
  - 1517 tests pass.

### Touched outside the home area
- `crates/vocabulary/**` (shared); `crates/rule-engine/__rules__/r508_1k_becomes_attacking.rs` (insert carries the player), `__methods__/rules/{resolve,affected_player}.rs`, `__methods__/datalog_legality/has_facts.rs`.

### Heads-up for other branches
- `cards::Attacking` is no longer a unit struct: build it as `Attacking(player)`; `With<Attacking>`/`has::<Attacking>()` are unchanged.

## 2026-12-02 — 702.14c landwalk

### Agreed with the user
- `landwalk(Filter)` (CR 702.14a: any land type/card type/supertype mix); `swampwalk()` = `landwalk(land() & subtype(SWAMP))`; uses `DEFENDING_PLAYER.controls(..)`.

### Changed
- `feat(vocabulary): 702.14c landwalk` — `keywords/r702_14c_landwalk.rs` (`THIS.cant_be(blocked()).as_long_as(&DEFENDING_PLAYER.controls(land)).per(BLOCKERS)`), `terms::LandwalkFilter`, `CantRestriction::as_long_as`, `card_text::{land, swampwalk, islandwalk, forestwalk, mountainwalk, plainswalk}` (all five in `terms::ALL`), fixtures `BOG_WRAITH`, `SWAMP`.
  - Rule-engine Datalog: `translate_holds` gained a `CountOf(_, 1 or more)` arm via new `DatalogLegality::count_holds` (one helper rule over a fresh object, with the `attacking_player`/`controller` join for "controlled by the defending player"). Red first: the new game test failed with `Untranslatable(CountOf(..))` from `legal_actions`.
  - Test `a_creature_with_swampwalk_cannot_be_blocked_while_the_defending_player_controls_a_swamp` (Bog Wraith vs Grizzly Bears): with a Swamp the block is illegal in `LegalActions` and rejected; without one the block succeeds; `assert_legal_actions_agree` both times. 1518 tests pass.
- Note: all landwalks share one keyword id, so `with(swampwalk())` matches any landwalk (fine until a card asks for "creatures with swampwalk").

### Touched outside the home area
- `crates/vocabulary/**` (shared); `crates/rule-engine/__rules__/r509_1a_declare_blockers.rs` (test), `src/legality/datalog_legality.rs` + `__methods__/datalog_legality/{translate_holds,count_holds}.rs` (home area).

## 2026-12-02 — card_text root speaks Filters

### Agreed with the user
- Option A: the `card_text::` root has one meaning per word and it is a Filter; the Condition versions stay in `card_text::conditions::` (what `rules::` re-exports). B (merging Filter and Condition) rejected: it loses the compile error for event-level questions used as filters.

### Changed
- `refactor(vocabulary): card_text root builders return Filters` — `card_text::{card_type, subtype, supertype, color}` now return `logic::Filter` (moved to `filters.rs`), plus new `white()`, `blue()`, `red()`, `green()`. `swampwalk()` etc. read `landwalk(land() & subtype(SWAMP))`. Four in-crate test sites now call `card_text::conditions::card_type`. New test `swampwalk_is_landwalk_over_swamps`. 1519 tests pass.

### Heads-up for other branches
- `card_text::{card_type, subtype, supertype, color}` are Filters now; use `card_text::conditions::x` (or `rules::x`) where a bare Condition is needed. Filters still deref to their Condition.

## 2026-12-02 — keyword triggers (1/3): Modification::Triggered

### Agreed with the user
- Plan: keywords can carry triggered abilities; characteristics pick them up; trigger rules read characteristics; prowess first (`YOU.cast(spell() & !card_type(CREATURE))`).

### Changed
- `feat(vocabulary): Modification::Triggered` — new variant `Triggered(Box<TriggeredAbility>)` + `From<TriggeredAbility>`; `Hash` derived on `TriggeredAbility`, `logic::Effect`, `logic::Target` (needed by `Modification: Hash`). Rule-registry matches treat it as "not a rule change". No behaviour change; 1519 tests pass.

### Touched outside the home area
- `crates/vocabulary/**` (shared); `crates/rule-engine/src/rules/rule_registry.rs`, `__methods__/rule_registry/keyword_restriction_ids.rs` (one match arm each).

## 2026-12-02 — YOU.cast(filter) and card type constants

### Agreed with the user
- Prowess reads `YOU.cast(spell() & !card_type(CREATURE))` (not `!creature()`, which per CR 109.2 means a creature permanent and would match creature spells).

### Changed
- `feat(vocabulary): YOU.cast(filter) and card type constants` — `You::cast(Filter) -> TriggerEvent` (= `(filter & controlled_by(YOU)).cast()`, CR 601.2a: the caster controls the spell); crate constants `ARTIFACT, CREATURE, ENCHANTMENT, INSTANT, LAND, PLANESWALKER, SORCERY` (`terms::CardType`). Extended `you.rs::test_usage`.

## 2026-12-02 — keyword triggers (2/3): triggers come from characteristics

### Changed
- `refactor(rule-engine): trigger rules read characteristics` — new `Characteristics::with_keyword_triggers` (each keyword's `Modification::Triggered` joins `triggered_abilities`), applied after effects and counters in `rules::characteristics`. Seven trigger rules (601.2i cast, 506.5 attack, 509.1i/509.3b/509.3g block, 510.3a combat damage, 119.9 life gain) now loop over `answers.characteristics(source).triggered_abilities` instead of the printed `definition.triggered_abilities()`, so triggers granted by keywords (and later by effects) count (CR 613.1f layer 6). Same behaviour for every existing card: 1520 tests pass.
- Not switched: `r603_6c_r700_4_leaves_the_battlefield` (dies triggers look back in time, CR 603.10a; needs last-known characteristics — revisit with persist/undying).

### Touched outside the home area
- `crates/rule-engine/__rules__/` (7 trigger rule files, loop source only), `src/cards/characteristics.rs`, `__methods__/characteristics/`, `__methods__/rules/characteristics.rs`.

## 2026-12-02 — keyword triggers (3/3): 702.108a prowess

### Changed
- `feat(vocabulary): 702.108a prowess` — `keywords/r702_108a_prowess.rs`: `whenever(YOU.cast(spell() & !card_type(CREATURE)), THIS.get(pt!(+1, +1)))` as `Modification::Triggered`; registered in `keywords/mod.rs`, `card_text`, `terms::ALL`; fixture `MONASTERY_SWIFTSPEAR` ({R}, 1/2 Human Monk, haste, prowess).
- Test `prowess_pumps_until_end_of_turn_when_its_controller_casts_a_noncreature_spell` (r601_2i): Lightning Bolt triggers it (2/3), Grizzly Bears does not, back to 1/2 next turn. Red check: with `.with_keyword_triggers()` removed the trigger count stays 0 and the test fails. 1521 tests pass.

### Touched outside the home area
- `crates/vocabulary/**` (shared); `crates/rule-engine/__rules__/r601_2i_cast_triggers.rs` (test).

## 2026-12-02 — exalted (1/3): THAT_CREATURE

### Agreed with the user
- Exalted plan: `THAT_CREATURE` (object the trigger was about), `provided(condition)` trigger conditions (checked once, CR 603.2, unlike 603.4 intervening if), exalted with Akrasan Squire.

### Changed
- `feat: triggers remember the object they were about (THAT_CREATURE)` — `PendingTrigger.object` and `TriggeredAbilityOnStack.object: Option<Entity>`; `TriggerQueue::push_checked(source, object, ability, answers)`; each trigger rule passes its object (cast: the spell; enters: the permanent; attack/creature-attacks: the attacker; blocks a creature: the attacker; blocks/becomes blocked/attacks unblocked/dies/combat damage: the source itself; beginning of step and life gain: none). New `ArgRef::TriggeringObjectOf(ArgId)` + `terms::arg_ref::THAT_CREATURE`, resolved from the ability's `TriggeredAbilityOnStack.object`. No behaviour change (1521 tests); exercised by the exalted test.

### Touched outside the home area
- `crates/vocabulary/src/terms/arg_ref.rs`; `crates/rule-engine/src/stack/`, all trigger rules under `__rules__/` (one argument each), `__methods__/rules/{resolve,affected_player}.rs`, a test initializer in `__methods__/targeting/is_legal_target.rs`.

### Heads-up for other branches
- `push_checked` takes a new `object` argument; `PendingTrigger`/`TriggeredAbilityOnStack` have a new `object` field.

## 2026-12-02 — exalted (2/3): provided(condition)

### Changed
- `feat(vocabulary): provided(condition) trigger condition` — `TriggerEvent::provided(Condition) -> Trigger`; `Trigger` and `TriggeredAbility` gained `provided: Option<Condition>`. `TriggerQueue::push_checked` checks `provided` and `intervening_if` when the event happens; only `intervening_if` goes onto the stack and is re-checked at resolution (CR 603.4), so `provided` is the CR 603.2 trigger condition. No card uses it yet (exalted next); 1522 tests pass.

### Touched outside the home area
- `crates/vocabulary/**` (shared); `crates/rule-engine/src/stack/trigger_queue.rs`.

### Heads-up for other branches
- `Trigger`/`TriggeredAbility` struct literals need `provided: None`.

## 2026-12-02 — exalted (3/3): 702.83a exalted

### Changed
- `feat(vocabulary): 702.83a exalted` — `keywords/r702_83a_exalted.rs`: `whenever((creature() & controlled_by(YOU)).attacks().provided(count(attacking() & creature()).is(exactly(1))), THAT_CREATURE.get(pt!(+1, +1)))`; new `ArgRef::get(got)` (targets `creature() & is(reference)`, like `THIS.get`); fixture `AKRASAN_SQUIRE` ({W}, 1/1 Human Soldier, exalted); registered in `keywords`, `card_text`, `terms::ALL`.
  - Engine fix: `r608_2_r608_2c_resolve::self_target_on_battlefield` only tried the ability's source for an untargeted "it gets" effect; it now also tries the trigger's object (`TriggeredAbilityOnStack.object`), so `THAT_CREATURE` effects land.
  - Test `exalted_pumps_a_creature_that_attacks_alone_once_per_instance` (r506_5): two Squires, Grizzly Bears attacks alone → 4/4 (702.83b, one trigger per instance), the other Bears stays 2/2; one Squire, two attackers → no trigger, no pending order, both 2/2. Red checks: without the resolve fix the Bears stayed 2/2; with `provided` ignored the two-attacker case asked to order two triggers. 1524 tests pass.

### Touched outside the home area
- `crates/vocabulary/**` (shared); `crates/rule-engine/__rules__/r608_2_r608_2c_resolve.rs` (candidate list), `__rules__/r506_5_r508_1m_r508_2a_r508_3a_attack_triggers.rs` (test).

## 2026-12-02 — cleanup: attacks alone is a provided() condition

### Changed
- `refactor: attacks alone is a provided() trigger condition` — removed `TriggerEvent::AttacksAlone` and its engine special case in `r506_5…attack_triggers`; `THIS.attacks_alone()` (Rogue Kavu's Oracle wording) now builds `THIS.attacks().provided(count(attacking() & creature()).is(exactly(1)))` and returns a `terms::Trigger` (body in `__methods__/this/attacks_alone.rs`). Rogue Kavu's two existing tests unchanged and green; 1525 tests pass.

### Touched outside the home area
- `crates/vocabulary/**` (shared); `crates/rule-engine/__rules__/{r506_5…attack_triggers,r603_4_intervening_if}.rs`, `__methods__/characteristics/write_triggered_markers.rs` (match arms).

### Heads-up for other branches
- `TriggerEvent::AttacksAlone` is gone; `THIS.attacks_alone()` returns `Trigger`, not `TriggerEvent`.

## 2026-12-03 — definitions as logic units (1/2): ATTACKS, ATTACKS_ALONE, subject.provided(definition)

### Changed
- `refactor(vocabulary)!: definitions are logic units` — new `logic::Definition` (a `Condition` newtype combinable with `& | !`, like `Filter`) and `logic::DefinitionRef { id, default }` (equal/hashed by id). Each named definition is a const in its own file under `crates/vocabulary/src/definitions/`, used bare, with its default meaning in the same file: `ATTACKS` (508.3a, default `Definition::event::<events::Attack>()`) and `ATTACKS_ALONE` (506.5, default `ATTACKS & count(attacking() & creature()).is(exactly(1))`). New `Condition::EventIs(EventId, holder)` and `Condition::Defines(DefinitionRef)`.
  - Triggers read subject-first: `THIS.provided(ATTACKS_ALONE)`, `(creature() & controlled_by(YOU)).provided(ATTACKS_ALONE)`, building `TriggerEvent::Provided { subject, definition }`. Rogue Kavu, Exalted, Borderland Marauder, Righteous Cause and the parser's "~ attacks" use it.
  - Removed: `THIS.attacks()`, `THIS.attacks_alone()`, `Filter::attacks()`, `TriggerEvent::{Attacks, CreatureAttacks}`, `TriggerEvent::provided`, the `provided` field on `Trigger`/`TriggeredAbility`.
  - Engine: `Rules::eval` (and the eval helpers) take `E: Event`; `EventIs` holds when the checked event is that event and its holder is the subject; `Defines` holds when the default holds, or (on one of the default's events) a `Target::Definition` Allow on the event's holder holds. `r506_5…attack_triggers` checks every `Provided` trigger whose definition is about `Attack`: subject against the ability context, definition against the `Attack` event. New helpers `eval_defines`, `eval_event_is`, `eval_count_of` (the last two keep `eval` under 100 lines).
  - `lele.toml` (vocabulary), user-requested: `flat_dir` for `src/definitions`, `no_comments` and `test_usage` exemptions for it.
  - Behaviour unchanged: all existing attack/exalted/Rogue Kavu/Righteous Cause tests green unchanged; 1530 tests pass.

### Touched outside the home area
- `crates/vocabulary/**` (shared), `crates/parser/{__methods__/ability_line/trigger_event.rs,src/grammar/ability_line.rs}`, `crates/rule-engine/{__rules__/r506_5…attack_triggers.rs,__rules__/r603_4_intervening_if.rs,__methods__/characteristics/write_triggered_markers.rs,__methods__/rules/*,src/rules/rules.rs,src/stack/trigger_queue.rs}`.

### Heads-up for other branches
- `.attacks()` is gone: write `THIS.provided(ATTACKS)` / `filter.provided(ATTACKS)`. `Trigger`/`TriggeredAbility` literals no longer have `provided`. `Rules::eval` needs an `Event`, not just `EventArgs`.

## 2026-12-03 — definitions as logic units (2/2): cards widen a definition with counts_as

### Changed
- `feat(vocabulary): all(filter).counts_as(definition)` — `terms::All::counts_as(impl Into<logic::Definition>)` (body `__methods__/all/counts_as.rs`): a `Target::Definition(id)` + `Change::Allow { holder, when: True }`, the holder taken from the definition's event (`ATTACKS_ALONE` → `Attack::ATTACKER`). A combination names no registered id, so the registry test reports it (CHANGEABLE_RULES §2); a named definition about no event has a registered id but no holder, so its `counts_as` silently changes nothing (all current definitions have an event). `vocabulary::DEFINITIONS` (constants.rs) lists every named definition; `RuleRegistry::engine` registers their ids. `ATTACKS`, `ATTACKS_ALONE` re-exported in rule-engine's crate root and prelude.
  - Fixture `TEST_ATTACKS_ALONE` ({W} enchantment: "Attacking creatures you control are considered to attack alone." — no printed card does this).
  - Test `exalted_pumps_a_creature_that_attacks_alone_once_per_instance` (r506_5): third scenario — the test enchantment, two Squires, two Bears attack → four exalted triggers to order, both Bears 4/4. Red check: with the `Allow` lookup in `eval_defines` switched off, it panics at "four exalted triggers to order". 1531 tests pass.

### Touched outside the home area
- `crates/vocabulary/**` (shared), `crates/rule-engine/{src/lib.rs,src/prelude/mod.rs,src/testing/**,__methods__/rule_registry/engine.rs,__rules__/r506_5…attack_triggers.rs}`.

## 2026-12-03 — definitions as logic units (3/3): LETHAL_DAMAGE, FIRST_COMBAT_DAMAGE_STEP, ASSIGNS_AGAIN move in

### Changed
- `refactor(vocabulary)!: every definition lives in src/definitions` — `LETHAL_DAMAGE` (glossary; default `event::<AssignCombatDamage>() & ArgAtLeastRemainingToughness(AMOUNT).of(TARGET)`), `FIRST_COMBAT_DAMAGE_STEP` and `ASSIGNS_AGAIN` (510.4; default `event::<JoinCombatDamageStep>() & !True`, widened by first strike / double strike) are `logic::Definition` consts, one file each, re-exported at the vocabulary root and listed in `DEFINITIONS`. Removed `terms::Definition` (`Statement<DefinitionId>`), `Statement::lethal_damage`, `DefinitionId::definition`, `terms::LETHAL_DAMAGE`; `rules::Definition` is now `logic::Definition`.
  - `Rules::defines(&definition, &event)` evaluates with the event's holder as the subject (`E::HOLDER`); `r510_4` and `blocked_damage_ext` pass the consts directly. The registry's definition ids come only from `DEFINITIONS`.
  - New `Definition::widened(when)` (body `__methods__/definition/widened.rs`): the shared `Target::Definition` + `Allow` builder behind `THIS.counts_as(..).when(..)`, `THIS.joins(..)` and `all(..).counts_as(..)`; the holder comes from the definition's event, so `CountsAsDefinition` no longer hardcodes `AssignCombatDamage::SOURCE`.
  - Behaviour unchanged: deathtouch, first strike and double strike tests green unchanged; 1530 tests pass (the removed `Statement::lethal_damage` test was the only one dropped).
  - Skill: CHANGEABLE_RULES "A definition is widened with `Allow`" points at the definition files.

### Touched outside the home area
- `crates/vocabulary/**` (shared), `crates/rule-engine/{__rules__/r510_4_combat_damage_steps.rs,src/cards/__traits__/blocked_damage_ext.rs,__methods__/rules/defines.rs,__methods__/rule_registry/engine.rs,src/rules/mod.rs}`.

### Heads-up for other branches
- `terms::Definition` / `rules::Definition::lethal_damage()` / `X.definition(cond)` are gone: use the consts (`LETHAL_DAMAGE`, …) with `answers.defines(&LETHAL_DAMAGE, &event)`.

## 2026-12-03 — docs: verdigris-vocabulary skill

### Changed
- `docs(skills): verdigris-vocabulary workflow` — new `.opencode/skills/verdigris-vocabulary/SKILL.md`: the building blocks (event, definition, filter, condition, role, effect, static, rule change, keyword), an Oracle-phrase → block table, the 7-step workflow for a new card/keyword/rule, the ordered "when is a new block allowed" test, worked examples from current code, too-specific-helper smells and a status section. Linked from `AGENTS.md`, `verdigris-style` §0 and `verdigris-rules-style` §0.
- `docs(skills): model the real game` — `verdigris-vocabulary` §0: changes mirror the CR's own model and the printed cards (the 509.1g/509.1h three-event split for blocking triggers as the example; one printed ability = one ability; CR names). §4: sugar for very common CR verbs is welcome when it expands to the general blocks only (`YOU.cast(filter)` == `(filter & controlled_by(YOU)).provided(CAST)`).

## 2026-12-03 — card text uses bare words

### Changed
- `refactor(vocabulary): card text uses bare DSL words` — keyword files (`src/keywords/`), definition files (`src/definitions/`) and vocabulary card fixtures start with `use crate::prelude::*;` and write `whenever`, `draw`, `creature()`, `THAT_CREATURE`, … without `card_text::` / `terms::arg_ref::`. The prelude now also exports `THAT_CREATURE` and `DEFENDING_PLAYER`. `lele.toml` (vocabulary, user-requested): the `prelude` `glob_import` also covers `src/keywords` and `src/definitions`. Skills (`verdigris-vocabulary` §0, `verdigris-style` §7) say so. No behaviour change; 1530 tests pass.

### Touched outside the home area
- `crates/vocabulary/**` (shared).

## 2026-12-03 — more definitions (1/4): ENTERS, CAST, one push_provided

### Changed
- `refactor(vocabulary)!: enters and cast are definitions` —
  - Engine: `TriggerQueue::push_provided(event, sources, answers)` (body `__methods__/trigger_queue/push_provided.rs`): 603.2 — every `subject.provided(definition)` ability of the sources whose definition is about the event and holds for it, the subject being the definition's holder in that event; once per event (603.2c). `r506_5…attack_triggers`, `r603_2_r603_6a_triggered_abilities` and `r601_2i_cast_triggers` each just call it.
  - Vocabulary: `Definition::event_by::<E>(holder)`; `ENTERS` (603.6a, `event::<EnterTheBattlefield>()`), `CAST` (601.2i, `event_by::<Cast>(Cast::SPELL)`: the spell becomes cast). Sugar `Players::cast(filter)` / `YOU.cast(filter)` == `(filter & controlled_by(players)).provided(CAST)` (test asserts it). Soul Warden: `another_creature().provided(ENTERS)`; Enchantress's Presence: `YOU.cast(enchantment_spell())`; prowess unchanged (`YOU.cast(..)`); parser "another creature enters" too.
  - Removed: `Filter::enters()`, `Filter::cast()`, `TriggerEvent::{Enters, CastSpell}`, the derived `TriggeredEnters` marker (it only ever kept a permanent's first enters ability; `CurrentMarkers.enters`, its `write_triggered_markers` arm, the `move_object` removal and the layers identity-test line go too).
  - No behaviour change; 1531 tests pass.
- Combat-damage note: `r510_3a` reads "combat damage" as "the source is attacking". No card can reach a difference today (only creatures deal creature-sourced damage, only attackers reach players), so the fix becomes part of the COMBAT_DAMAGE step (DealDamage gets `cause`), not a red-first fix.

### Touched outside the home area
- `crates/vocabulary/**` (shared), `crates/parser/__methods__/ability_line/*`, `crates/rule-engine/{__rules__/r506_5…,r601_2i…,r603_2…,r603_4…, __methods__/trigger_queue/*, __methods__/characteristics/*, src/stack/trigger_queue.rs, src/zones/move_object.rs, src/cards/mod.rs}`.

### Heads-up for other branches
- `.enters()` / `.cast()` and `TriggeredEnters` are gone: `filter.provided(ENTERS)`, `YOU.cast(filter)`.

## 2026-12-03 — more definitions (2/4): blocking follows the CR's state changes

### Changed
- `refactor!: blocking triggers read the CR's state changes` — new events `BecomeBlocking` (509.1g, written by `r509_1g` the first time a creature becomes a blocking creature), `BecomeBlocked` and `BecomeUnblocked` (509.1h, written by `r509_1h`: an attacker that wasn't blocked becomes blocked; once blockers are declared, every attacker with none becomes unblocked — the "blockers are declared" check moved here from `r509_3g`). Definitions `BLOCKS` (509.3a, `BecomeBlocking`), `BLOCKS_A_CREATURE` (509.3b, `DeclareBlocker`), `BECOMES_BLOCKED` (509.3c, `BecomeBlocked`), `ATTACKS_AND_ISNT_BLOCKED` (509.3g, `BecomeUnblocked`); role `BLOCKED_CREATURE` (`DeclareBlocker::ATTACKER`). `r509_1i…blocker_triggers`, `r509_3b…` and `r509_3g…` each call `push_provided`; the per-frame "fired" set is gone, "once per combat" comes from the event.
  - Cards: Chub Toad is one ability, `THIS.provided(BLOCKS | BECOMES_BLOCKED)` (its Oracle text); Murk Dwellers `THIS.provided(ATTACKS_AND_ISNT_BLOCKED)`; Ezuri's Archers `THIS.provided(BLOCKS_A_CREATURE & with(flying()).of(BLOCKED_CREATURE))`; parser "~ blocks or becomes blocked" yields that one trigger.
  - Removed: `THIS.{blocks, becomes_blocked, attacks_and_isnt_blocked, blocks_a_creature_with}`, `TriggerEvent::{Blocks, BecomesBlocked, AttacksAndIsntBlocked, BlocksACreatureWith}`.
  - rule-engine prelude re-exports every vocabulary definition, `with`, and the roles `BLOCKED_CREATURE`, `THAT_CREATURE`, `DEFENDING_PLAYER`.
  - Known gap, recorded in `r509_3b`'s Notes: a "blocks a creature" trigger's object is the blocker, so "that creature" (the blocked one) can't be written yet; no fixture needs it.
  - No behaviour change (the existing once-per-combat and once-per-attacker tests pass unchanged); 1531 tests pass.

### Touched outside the home area
- `crates/vocabulary/**` (shared), `crates/parser/__methods__/ability_line/trigger_event.rs`, `crates/rule-engine/{__rules__/r509_1g…,r509_1h…,r509_1i…,r509_3b…,r509_3g…,r603_4…, __methods__/rules_plugin/register_messages_and_resources.rs, __methods__/characteristics/write_triggered_markers.rs, src/prelude/mod.rs, src/testing/__fixtures__/cards/ezuris_archers.rs}`.

## 2026-12-03 — more definitions (3/4): GAINS_LIFE, DEALS_COMBAT_DAMAGE

### Changed
- `refactor!: life gain and combat damage triggers are definitions` —
  - `DealDamage` gets the `cause` argument CHANGEABLE_RULES §6.4 asks for: `AssignCombatDamage::ID` from 510.1/510.2 combat damage, `RESOLUTION_CAUSE` from a resolving spell.
  - `DEALS_COMBAT_DAMAGE` (glossary "Combat Damage": `event::<DealDamage>() & CausedBy(AssignCombatDamage::ID)`). This replaces `r510_3a`'s "the source is attacking" reading of combat damage, which the glossary contradicts (blockers deal combat damage too; an attacking creature's noncombat damage is not combat damage); no fixture could tell the two apart, so there was no red test. Scroll Thief: `THIS.provided(DEALS_COMBAT_DAMAGE & player().of(recipient()))`; parser too.
  - `GAINS_LIFE` (119.9, `event::<GainLife>()`); new `YOU.provided(definition)` (a player subject: `Filter::from(YOU).provided(..)`). Ajani's Pridemate: `YOU.provided(GAINS_LIFE)`.
  - `r119_9` and `r510_3a` each call `push_provided`.
  - Removed: `TriggerEvent::{GainLife, DealsDamage}`, `YOU.gains_life()`, the trigger-side `THIS.deals(COMBAT_DAMAGE / DAMAGE).to(..)` (`DamageFilter`, `terms::DealsDamage(bool)`, `__methods__/deals_damage/`). The effect side `THIS.deals(damage(3)).to(target(..))` stays.
  - Tests: `deal_damage_args_are_bound` lists the new `CAUSE` argument; `damage_before_graveyard_orders_history_and_keeps_last_known_power` expects one more history row (one per argument). 1530 tests pass.

### Touched outside the home area
- `crates/vocabulary/**` (shared), `crates/parser/__methods__/ability_line/trigger_event.rs`, `crates/rule-engine/{__rules__/r119_9…,r510_1…combat_damage.rs,r510_3a…,r603_4…,r608_2…resolve.rs, __methods__/**, src/abilities/mod.rs, src/rules/*, src/prelude/mod.rs, __legality_rules__/event_args_tests.rs}`.

### Heads-up for other branches
- `DealDamage { .., cause }` is required. `YOU.gains_life()` and `THIS.deals(COMBAT_DAMAGE)` are gone: `YOU.provided(GAINS_LIFE)`, `THIS.provided(DEALS_COMBAT_DAMAGE & ..)`.

## 2026-12-03 — more definitions (4/4): DIES

### Changed
- `refactor!: dies is a definition` — new event `LeaveTheBattlefield { permanent, new_object }` (603.6c "moves from the battlefield to another zone"; 400.7 new object), written by `r603_6c_r700_4_leaves_the_battlefield` when a permanent loses `OnBattlefield` and has a `LeftZone`. `DIES` (700.4) = `event::<LeaveTheBattlefield>() & in_zone(GRAVEYARD, NEW_OBJECT.owner()).of(NEW_OBJECT)`. The rule calls `push_provided` with the battlefield plus the leaving permanent as sources (603.10a look back). Spore Crawler `when(THIS.provided(DIES), draw(1))`, Test Last Stand `THIS.provided(DIES).if_(..)`, parser "~ dies". Removed `THIS.dies()`, `TriggerEvent::Dies`.
  - `TriggerEvent` is now `Provided` + `BeginningOfStep` + `BeginningOfNextCleanup`.
  - Not changed: Tragic Slip's `happened(creature().died()).this_turn()` (history `EventPattern::Died`), a later step.
  - Untested corner: "dies" with Leyline of the Void exiling instead (the graveyard leaf); the old code had the same check and no test either.
  - Skills: `verdigris-vocabulary` §7 and `verdigris-style` §10 status updated. 1530 tests pass.

### Touched outside the home area
- `crates/vocabulary/**` (shared), `crates/parser/{__methods__/ability_line/*,src/grammar/ability_line.rs}`, `crates/rule-engine/{__rules__/r603_6c…,r603_4…, __methods__/characteristics/write_triggered_markers.rs, __methods__/rules_plugin/register_messages_and_resources.rs, src/testing/__fixtures__/cards/test_last_stand.rs}`.
- `docs(skills): mandatory rules check` — `verdigris-vocabulary` §3 step 1 (and §0): before any rule, keyword, card effect or definition change, quote the owning rule with all sub-rules, its glossary / "See rule" definitions, the rules that change it (614 replacement, 603.10 look back, 613 layers, 506.4, 603.2c, copies, multiplayer) and the interacting cards, each tested or named in `# Notes` (example: `DIES` + Leyline of the Void, 614.6). Same item in the `verdigris-rules-style` checklist; new AGENTS.md rule 11 (old 11 is now 12; references updated).

## 2026-12-03 — freeze last known information at the zone change

### CR quoted (docs/MagicCompRules-20250919.txt:1945,2791)

> 400.7. An object that moves from one zone to another becomes a new object with no memory of, or relation to, its previous existence. This rule has the following exceptions.
>
> 608.2h If an effect requires information from the game (such as the number of creatures on the battlefield), the answer is determined only once, when the effect is applied. If the effect requires information from a specific object, including the source of the ability itself, the effect uses the current information of that object if it’s in the public zone it was expected to be in; if it’s no longer in that zone, or if the effect has moved it from a public zone to a hidden zone, the effect uses the object’s last known information. See rule 113.7a. If an ability states that an object does something, it’s the object as it exists—or as it most recently existed—that does it, not the ability.

### Changed
- `feat(rule-engine): freeze last known information at the zone change` — new `zones::LastKnown(cards::Characteristics)` (`src/zones/__basic__/components.rs`), inserted on the OLD entity when it gains `LeftZone` by `zones::bevy_systems::freeze_last_known` (`Added<LeftZone>` + `Without<LastKnown>`). One system, not 11 copies: `move_object.rs`'s 11 callers are untouched. `Rules::characteristics` (`__methods__/rules/characteristics.rs`) returns the snapshot before recomputing, so every reader (history `Was` facts, trigger sources, keywords, mods) sees LKI. An object moving twice keeps its own first snapshot; the `LeftZone` chain stays visibility-only.
- Scheduling (`__methods__/rules_plugin/add_last_known_systems.rs`): first in `StateBasedActions` (before `r611_3a`, so effects that ended when the source left cannot enter the snapshot), and before `RuleSet::Turn` / `RuleSet::StateBased` in `Update`, so a move from an earlier set is frozen before any trigger or resolution read. `Added<LeftZone>` is applied before the snapshot is taken; `characteristics()` reads `CardDefinition`/`Counters`/`ContinuousEffect`, not the components `move_object` removes (`src/zones/move_object.rs:21` — `OnBattlefield`, `Creature`, …), so those removals cannot change the snapshot. CR quotes live in the `# See also` of `r603_6c_r700_4_leaves_the_battlefield.rs`: LELECORE015 bans comments in `src/`, and LELE020 puts behaviour-free components in `__basic__/` (both diagnostics were hit and fixed in code, not in `lele.toml`).
- Red first: `test_last_stand_uses_last_known_power` gained a cleanup step after Disfigure killed Test Last Stand and a read of `Rules::characteristics(old)`: RED `Some(3,3)` vs `Some(1,1)` (the until-end-of-turn effect expired, recompute drifted), GREEN after the freeze. `damage_before_graveyard_orders_history_and_keeps_last_known_power` and the `move_object` test still pass. Full suite: 1531 passed, 21 skipped.

### Touched outside the home area
- `docs/branch-notes/verdigris-datalog.md` (this entry only). No shared `crates/vocabulary/**` change.

### Heads-up for other branches
- `LastKnown` is a rule-engine component on the OLD entity; do not follow `LeftZone` to read characteristics — `characteristics()` now returns the snapshot, so a moved object's power/types/keywords are frozen at its own zone change.
- If a later feature moves an object twice on purpose (610.3 "return it", 603.6c), keep the first snapshot: do not update `LastKnown` on the new entity.

## 2026-12-03 — last known information reaches the direct characteristic readers

### CR quoted (docs/MagicCompRules-20250919.txt:1100,1102,2791,800,4529,4531)

> 702.80a Wither is a static ability. Damage dealt to a creature by a source with wither isn’t marked on that creature. Rather, it causes that source’s controller to put that many -1/-1 counters on that creature. See rule 120.3.
>
> 702.80b If an object changes zones before an effect causes it to deal damage, its last known information is used to determine whether it had wither.
>
> 120.3d Damage dealt to a creature by a source with wither and/or infect causes that source’s controller to put that many -1/-1 counters on that creature.
>
> 120.3e Damage dealt to a creature by a source with neither wither nor infect causes that much damage to be marked on that creature.
>
> 113.7a Once activated or triggered, an ability exists on the stack independently of its source. … In both instances, if the source is no longer in the zone it’s expected to be in at that time, its last known information is used. The source can still perform the action even though it no longer exists.
>
> 608.2h … if it’s no longer in that zone … the effect uses the object’s last known information. See rule 113.7a. …

### Changed
- `feat(rule-engine): damage sources and conditions read last known information` (this commit). Every direct characteristic read now checks `zones::LastKnown` first and falls back to the live component, so objects still in their zone keep the same behaviour: `__methods__/rules/eval_characteristic.rs` (power/toughness conditions), `__methods__/rules/remaining_toughness.rs`, `__methods__/rules/eval_has_keyword.rs` (drops the `OnBattlefield` gate for a snapshotted source — this is the wither/deathtouch/lifelink/infect question), `__methods__/rules/eval_color.rs` (colours changed by effects), and `__methods__/datalog_legality/entity_facts.rs` (Power/Toughness/colour/keyword facts for the Datalog path).
- `rules::replaced` already saw wither through `Rules::characteristics` → `mods` → LKI; the missing read was `eval_has_keyword`'s `OnBattlefield` gate, and the red test asserts both answers on the same moved source.
- Red first: `__rules__/r120_3e_damage_to_a_creature.rs::wither_damage_puts_minus_one_minus_one_counters_instead_of_marking_damage` extended after the damage exchange (Sickle Ripper dies to Giant Spider) with `assert!(answers.replaced(DAMAGE_MARKED, &event).is_some())` and an `answers.eval(has_keyword(wither).of(DealDamage::SOURCE), ..)` assert. The second assert failed with a plain assertion panic before the fix; both pass after. No new fixture card, no vocabulary/parser change; full suite 1531 passed, 21 skipped (slowest 8.545 s).
- `entity_facts` also reorganized to keep its facts into one local `add` closure: `clippy::too_many_lines` (100) fired after the LKI branches, and shortening names with a local `DatalogLegality as L` alias fixed it without `#[allow]` or a config change.

### Touched outside the home area
- `crates/rule-engine/__rules__/r120_3e_damage_to_a_creature.rs` — test only; leash-granted. `__methods__/rules/*` — rule-engine owned; leash-granted. `__methods__/datalog_legality/entity_facts.rs` — home area (legality).
- `docs/branch-notes/verdigris-datalog.md` — this entry. No `crates/vocabulary/**`, `lele.toml`, `clippy.toml`, justfile, prek.toml or verdigris-lint change; the "relaxes rules" banner is unchanged (8 entries).

### Heads-up for other branches
- `eval_has_keyword` no longer requires `OnBattlefield` when the entity has `LastKnown`: a moved damage source keeps its snapshotted keywords. Battlefield objects take the old path unchanged.
- A rule should still ask `Rules::characteristics` / `rules::has_keyword` rather than reading `EffectivePT` or `EffectiveColors` directly; the LKI branch is a safety net, not a new API.
- No fixture reaches a real "source leaves, then a later effect makes it deal damage" (702.80b) game: the only wither card is Sickle Ripper, whose damage is combat damage while it is on the battlefield. The red test checks the LKI keyword decision on a moved source; the full end-to-end case would need a real card such as Flayer of the Hatebound plus its effect shape (vocabulary/parser work), so it was not invented here.

## 2026-12-03 — Perilous Myr fixture card (data only)

### CR quoted (docs/MagicCompRules-20250919.txt:3217,850,2575,2623)

> 700.4. The term dies means "is put into a graveyard from the battlefield."
>
> 115.4. Some spells and abilities that refer to damage require "any target," "another target," "two targets," or similar rather than "target [something]." These targets may be creatures, players, planeswalkers, or battles. …
>
> 603.3d The remainder of the process for putting a triggered ability on the stack is identical to the process for casting a spell listed in rules 601.2c–d. …
>
> 603.10a Some zone-change triggers look back in time. These are leaves-the-battlefield abilities, …

The card's own Oracle text is the spec for the fixture: Perilous Myr, artifact creature — Myr, {2}, 1/1, "When Perilous Myr dies, it deals 2 damage to any target."

### Changed
- `test(fixtures): Perilous Myr` (this commit) — data only, no engine change. New shared reference card `crates/vocabulary/src/testing/__fixtures__/cards/perilous_myr.rs` (`cards::artifact_creature("Perilous Myr", cost![2], pt!(1, 1))` + `when(THIS.provided(DIES), THIS.deals(damage(2)).to(target(1, any_target())))`), with its `mod`/`pub use` chain through `cards/mod.rs`, `__fixtures__/mod.rs` and `src/testing/mod.rs`, and an entry in `REFERENCE_CARDS`. New rule-engine wrapper fixture `crates/rule-engine/src/testing/__fixtures__/cards/perilous_myr.rs` (`testing::Card::from_reference`), with the same chain and an entry in `ALL_CARDS`. Modelled on `spore_crawler.rs` in both crates and the trigger/target syntax of `lightning_bolt.rs`.
- No subtype: `MYR` is not a `terms::SubtypeId` in `crates/vocabulary/src/constants.rs:62-74`, and the existing `DARKSTEEL_MYR` fixture (`crates/rule-engine/src/testing/__fixtures__/cards/darksteel_myr.rs:6-9`) omits its subtype too; adding one is outside this job's leash.
- No inline definition test: the vocabulary fixture convention (`spore_crawler.rs:1-10`, `soul_warden.rs:1-10`) has none; `REFERENCE_CARDS`' `reference_cards_match_their_definitions` covers the new definition. No red-first test: the job adds data only (plan-C1 §6 Job 1). `all_cards_lists_every_fixture_card` stays green because each new export is matched by one `ALL_CARDS` entry.
- Gate: `just check-crate vocabulary` and `just check-crate verdigris-rule-engine` pass; `just fmt` passes; full `just t` is 1531 passed, 21 skipped (slowest 8.472 s). The literal gate command `just check-crate verdigris-vocabulary` is not a valid alias in this justfile (the crate is named `vocabulary`: `crates/vocabulary/Cargo.toml:2`, `justfile:36-49`), so the equivalent `just check-crate vocabulary` was run instead. No existing all-cards test failed, so both `all_cards.rs` entries remain.

### Touched outside the home area
- `crates/vocabulary/src/testing/**` — shared bottom data layer, no branch owns it; additive only (fixture, re-exports, `REFERENCE_CARDS`).
- `crates/rule-engine/src/testing/**` — fixture and re-exports; no rule system, `__methods__/` or production code touched.
- `docs/branch-notes/verdigris-datalog.md` — this entry. No `lele.toml`, `clippy.toml`, justfile, prek.toml or verdigris-lint change; no parser change.

### Heads-up for other branches
- `vocabulary::testing::PERILOUS_MYR` and `crate::testing::PERILOUS_MYR` (rule-engine, `testing` feature) are new public fixtures. The parser's GREEN list and `oracle_fixture_cards.json` were not touched: Perilous Myr is not in that JSON.
- The card's trigger has a target (CR 603.3d / 115.4), which no rule implements yet. It is safe as data, but a `MockGame` scenario that resolves it cannot choose a target until the `r603_3d` work lands; see plan-C1 §3/§7.

## 2026-12-03 — CR 603.3d targets for triggered abilities

### CR quoted (docs/MagicCompRules-20250919.txt:2575,842,2448,2774)

> 603.3d The remainder of the process for putting a triggered ability on the stack is identical to the process for casting a spell listed in rules 601.2c–d. If a choice is required when the triggered ability goes on the stack but no legal choices can be made for it, or if a rule or a continuous effect otherwise makes the ability illegal, the ability is simply removed from the stack.
>
> 115.1d A triggered ability is targeted if it identifies something it will affect by using the phrase “target [something],” where the “something” is a phrase that describes an object and/or player. The target(s) are chosen as the ability is put on the stack; see rule 603.3d.
>
> 601.2c The player announces their choice of an appropriate object or player for each target the spell requires. …
>
> 608.2b If the spell or ability specifies targets, it checks whether the targets are still legal. …

### Changed
- `feat(rule-engine): triggered abilities choose targets (603.3d)` (this commit) — new `__rules__/r603_3d_trigger_targets.rs` returning `(ask_for_trigger_targets, take_the_chosen_trigger_target).chain()`, with 603.3d quoted verbatim and 115.1d under `# See also`. The ask mirrors `r601_2c_targets.rs:92-115` with the ability instance as source/context, reuses `id: TARGET`, uses the instance's `Controller`, and checks `DatalogLegality::pick_candidates`; with no legal candidate it despawns the instance (603.3d "simply removed from the stack"). The take step inserts `stack::ChosenTarget` on the instance and removes the `CastingStage` that `r601_2c`'s own take step also writes there — without that removal `r117_4_priority` treats the trigger as "still casting" and never resolves it.
- Registered in `__rules__/mod.rs` and immediately after `r603_3_triggers_on_stack` in `__methods__/rules_plugin/add_state_based_systems.rs`; the exact `Update` `systems_len` assertion moves `Some(10)` → `Some(12)`.
- Red first: new `perilous_myr_deals_damage_to_the_chosen_target` in `__rules__/r603_6c_r700_4_leaves_the_battlefield.rs`, using the landed Perilous Myr fixture. It first failed with `target_choice() == None` (no ask for a trigger). The final test answers with `TestPlayerActions::of(p1).targeting(p2)` — the controller of a dies trigger is the source's controller (603.3a), here p1, not the active player p2 — and asserts `game.life(p2) == 18`. Spore Crawler's existing test was left intact (AGENTS rule 8, one behaviour one test).
- `THIS.get(..)` abilities (Ajani's Pridemate, Borderland Marauder, Rogue Kavu, Chub Toad, Murk Dwellers) store an internal `Target` equal to `Target::from(THIS)` (`crates/vocabulary/src/logic/target.rs:13-19`, `__methods__/arg_ref/get.rs:6-11`), but their Oracle text has no "target", so 115.1d says they are not targeted. The ask skips that internal target; without the guard the full suite regressed at `r119_9_life_gain_triggers::setting_a_players_life_total_up_puts_a_counter_on_pridemate` and those triggers were despawned.
- No vocabulary, parser, `lele.toml`, `clippy.toml`, justfile, prek.toml or verdigris-lint change. Gate: `just check-crate verdigris-rule-engine`, `just fmt` and full `just t` (1533 passed, 22 skipped) all green. The focused test hit the 3-run cap while the test script (priority timing) and two engine discoveries were being diagnosed; each later run followed a concrete fix found through separate diagnostic tests, which were removed.

### Touched outside the home area
- `crates/rule-engine/__rules__/**` — rule systems are `verdigris-rule-engine`'s home area; leash-granted by the orchestrator.
- `crates/rule-engine/__methods__/rules_plugin/add_state_based_systems.rs` — registration and the systems-len assertion; leash-granted. No legality file changed.
- `docs/branch-notes/verdigris-datalog.md` — this entry. The "lele.toml relaxes rules" banner is unchanged (8 entries).

### Heads-up for other branches
- Triggered abilities now write a `TARGET` ask. A spell and a trigger wanting targets at the same time still share one `PendingChoice`; no work here for that case.
- Because `TARGET` is reused, `r601_2c::take_the_chosen_targets` also inserts `ChosenTarget` + `CastingStage::AwaitingPayment` on an instance; the new take step removes the `CastingStage`. If r601_2c is later changed to require a `CardDefinition`, keep the instance's `ChosenTarget` write in `r603_3d`.
- Internal object references (`THIS.get`, `ArgRef::get`) must stay out of the "declared target" path. If vocabulary later models them without `Effect::target`, drop the `target == Target::from(THIS)` guard.
- 608.2b still skips ability instances (`__rules__/r608_2b_illegal_targets.rs:44-55`): a target that becomes illegal after being chosen is not rechecked (plan-C1 §7 risk 3). Separate job.
- No fixture reaches a targeted trigger whose filter can have no legal choices (every player is always an `any_target()` candidate); the despawn branch is recorded by an `#[ignore = "needs …"]` test in the new rule file.

## 2026-12-03 — Job C2: LKI deathtouch end to end (RED, NOT COMMITTED)

### CR quoted (docs/MagicCompRules-20250919.txt:800,2791,3836,5411)

> 113.7a … if the source is no longer in the zone it’s expected to be in at that time, its last known information is used. The source can still perform the action even though it no longer exists. … it’s the object as it exists—or as it most recently existed—that does it, not the ability.
>
> 608.2h … if it’s no longer in that zone … the effect uses the object’s last known information. See rule 113.7a. …
>
> 702.2b A creature with toughness greater than 0 that’s been dealt damage by a source with deathtouch since the last time state-based actions were checked is destroyed as a state-based action. See rule 704.
>
> 704.5h If a creature has toughness greater than 0, and it’s been dealt damage by a source with deathtouch since the last time state-based actions were checked, that creature is destroyed. Regeneration can replace this event.

### Changed
- `deathtouch_from_a_dead_source_uses_last_known_information` in `crates/rule-engine/__rules__/r704_5h_deathtouch_damage.rs:163-216` (uncommitted): real Perilous Myr + Bladebrand + Murder + Giant Spider scenario, with a no-Bladebrand control arm. Main arm RED at `:191` (`assert!(game.moved(spider).to(GRAVEYARD).of(p2))`): the Spider takes 2 damage but survives. Test-module code only; no production change made.
- Runner cap hit (3 runs). Full report: `.local-run/orchestrator/2026-12-03-last-known-information/report-C2.md`.
- Gates: `just check-crate verdigris-rule-engine` and `just fmt` green. Full `just t` fails on this one test (771 passed, 1 failed, 22 skipped of 772 run; 762 not run due to fail-fast), so no commit or push was made.

### Touched outside the home area
- `crates/rule-engine/__rules__/**` — rule-engine test module; leash-granted by the orchestrator. No legality file changed.
- `docs/branch-notes/verdigris-datalog.md` — this entry. No `lele.toml`, `clippy.toml`, justfile, prek.toml or verdigris-lint change; the "lele.toml relaxes rules" banner is unchanged (8 entries).

### Heads-up for other branches
- Root cause is outside this job's leash: `crates/rule-engine/__rules__/r608_2_r608_2c_resolve.rs:65,92,389-394` writes `DealDamage { source: spell }` where `spell` is the stack object. For a trigger that object is the instance spawned at `r603_3_triggers_on_stack.rs:44`, not the source permanent; 113.7a requires the object (or its LKI) to do the damage. `eval_has_keyword`'s LKI branch therefore never sees the dead Myr's deathtouch and 704.5h never destroys the Spider. A separate, production-authorized job on the owning branch (`crates/rule-engine/AGENTS.md` assigns rule systems to `verdigris-rule-engine`) is needed.
- Diagnostics proved Jobs A/B still work: the dead Myr's `LastKnown` contains deathtouch and `answers.eval(has_keyword(deathtouch).of(DealDamage::SOURCE), ...)` is true when the event's source is the Myr (`237v0`); the actual event source was the instance (`273v0`).
- The red test is left in the working tree, uncommitted, as the red-first proof. Do not commit it as-is: pre-commit/pre-push hooks run the tests.

## 2026-12-03 — Job C2b: an ability's damage comes from its source object (608.2h)

### CR quoted (docs/MagicCompRules-20250919.txt:800,2791,1082,1090)

> 113.7a … The source can still perform the action even though it no longer exists.
>
> 608.2h … If an ability states that an object does something, it’s the object as it exists—or as it most recently existed—that does it, not the ability.
>
> 120.1 An object that deals damage is the source of that damage.
>
> 120.2b Damage may be dealt as an effect of a spell or ability. The spell or ability will specify which object deals that damage.

### Changed
- `request_damage` in `crates/rule-engine/__rules__/r608_2_r608_2c_resolve.rs:400-404` now uses `TriggeredAbilityOnStack.source` as `DealDamage::source` for a resolving ability; spells keep `source: spell` because they have no `TriggeredAbilityOnStack`. 608.2h is quoted verbatim under `# See also` of that file's system doc (`:53-62`).
- C2's red test `deathtouch_from_a_dead_source_uses_last_known_information` (`r704_5h_deathtouch_damage.rs:163`) is green; C1b's `perilous_myr_deals_damage_to_the_chosen_target` stays green. Gates: `just check-crate verdigris-rule-engine`, `just fmt`, full `just t` (1534 passed, 22 skipped; slowest 8.989 s).

### Touched outside the home area
- `crates/rule-engine/__rules__/**` — the fix in `r608_2_r608_2c_resolve.rs` and C2's test in `r704_5h_deathtouch_damage.rs`; path ownership lifted by the orchestrator. No legality file, no vocabulary block and no `lele.toml` change.
- `docs/branch-notes/verdigris-datalog.md` — this entry. The "lele.toml relaxes rules" banner is unchanged (8 entries).

### Heads-up for other branches
- Left unchanged deliberately: `AbilityContext { spell_or_ability }` still names the stack object (`r608_2:186-188,218-220,246-248`), and `self_target_on_battlefield` / `request_exile` already use `ability.source` (`r608_2:189,305`). Changing the damage source means `DealDamage::SOURCE` rule changes (deathtouch, wither, lifelink, infect) now look up the source object, whose `LastKnown` carries its keywords.
- 608.2b still rechecks only `CardDefinition`, so ability-instance targets are not rechecked on resolution (plan-C1 §7 risk 3). Separate job.
- The red test and the fix travel in the same commit; the C2 entry above is the history of the RED state.

## 2026-12-03 — Job M1: one shared may choice + accept/decline helpers

### CR quoted (docs/MagicCompRules-20250919.txt:305,2580,2780)

> 103.6. Some cards allow a player to take actions with them from their opening hand. Once the mulligan process (see rule 103.5) is complete, the starting player may take any such actions in any order. Then each other player in turn order may do the same.
>
> 603.5. Some triggered abilities’ effects are optional (they contain “may,” as in “At the beginning of your upkeep, you may draw a card”). These abilities go on the stack when they trigger, regardless of whether their controller intends to exercise the ability’s option or not. The choice is made when the ability resolves.
>
> 608.2d. If an effect of a spell or ability offers any choices other than choices already made as part of casting the spell, activating the ability, or otherwise putting the spell or ability on the stack, the player announces these while applying the effect. The player can’t choose an option that’s illegal or impossible.

### Changed
- Refactor, no behaviour change and no new behaviour test. `MAY` (`src/constants.rs:27-40`) quotes all three CR rules; `PickChoice::from_may(player, candidate, source)` (`src/actions/pick_choice.rs:20-24`, body `__methods__/pick_choice/from_may.rs:9`) builds one `Pick` with `Count::up_to(1)` and a single candidate. LELE037 requires the `from_` name for a three-argument constructor, so the planned `may(...)` is `from_may(...)`.
- `show_may.rs:23-30` now offers ONE may ask per candidate instead of one `up_to(n)` ask; `first_queued` still groups the per-candidate may asks of one player into the same combined `up_to(n)` pick, so the two ordering tests keep their raw `Choose([card1, card2])` and their assertions. `Choice::is_may_of(E::ID)` became `Choice::is_may()` (`src/actions/choice.rs:26`); `answer_may.rs:19`, `hook_cards.rs:33` and `hooks_done.rs:21` use it.
- Test verbs `p.accept()` / `p.decline()` (`src/testing/__app__/test_player.rs:74-77`, `test_player_actions.rs:81-97`) add `PlayStep::AnswerMay` (`src/testing/__app__/__basic__/enums.rs:10`); `play.rs:22-38` ticks once so the ask is visible, reads the pending may and sends the existing `Action::Choose(candidates)` / `Choose(vec![])`. No new `Action` variant.
- `__methods__/mock_game/act_checked.rs` extracts the rejection check that `play` repeated four times: clippy's `too_many_lines` denied the longer `play` body, and no `#[allow]` was added.
- May answers switched to the verbs in `r103_6_opening_hand_actions.rs:52,277,291,296` and `r103_6a_begin_the_game_on_the_battlefield.rs:42,69,90`; every assertion in both files is unchanged. Raw `game.act(Choose(...))` stays only where the test checks rejection or an explicit candidate order.
- Gates green: `just fmt`, `just check-crate verdigris-rule-engine`, `just t r103_6` (15/15), full `just t` (1536 passed, 22 skipped; slowest 9.36 s).

### Touched outside the home area
- `crates/rule-engine/**` outside `src/legality/`, `__legality_rules__/` and `__methods__/datalog_legality/`: `src/constants.rs`, `src/lib.rs`, `src/actions/`, `src/rules/__bevy_systems__/`, `src/testing/__app__/`, `__methods__/pick_choice/`, `__methods__/mock_game/` and the two 103.6 rule test modules — leash-granted by the orchestrator. No vocabulary block, fixture card or legality file changed.
- `docs/branch-notes/verdigris-datalog.md` — this entry. No `lele.toml`, `clippy.toml`, justfile or lint-rule change; the "lele.toml relaxes rules" banner is unchanged (8 entries).

### Heads-up for other branches
- A may choice now carries `ChoiceId("may")` (`MAY`), not `*E::ID`; `Choice::is_may_of(event)` is gone, use `Choice::is_may()`. `Then::May` registrations remain per event type through `PendingMayAsks<E>` / `AcceptedMays<E>`.
- Only `Hooked<events::OpeningHandAction>` wires `show_may` / `answer_may` today. A second event wiring mays would share one `MAY` id: `answer_may::<E>` keys on the pending event's candidate, so each system still handles its own asks, but this has not been exercised.
- `accept()` answers every candidate of the grouped pending may (`first_queued` merges them); use a raw `Choose([...])` when a test needs a subset or a particular order. `decline()` always sends `Choose(vec![])`.
- `PlayStep::AnswerMay` calls `game.tick()` before reading `PendingChoice` because the ask becomes visible in the frame after it is announced; this is test-driver timing only, no game-rule change.

## 2026-12-03 — Job M2: "you may" on card effects (608.2d) and Goblin Arsonist

### CR quoted (docs/MagicCompRules-20250919.txt:2580,2774,2778,2780,2791,2804)

> 603.5. Some triggered abilities’ effects are optional (they contain “may,” as in “At the beginning of your upkeep, you may draw a card”). These abilities go on the stack when they trigger, regardless of whether their controller intends to exercise the ability’s option or not. The choice is made when the ability resolves.
>
> 608.2d If an effect of a spell or ability offers any choices other than choices already made as part of casting the spell, activating the ability, or otherwise putting the spell or ability on the stack, the player announces these while applying the effect. The player can’t choose an option that’s illegal or impossible, with the exception that having a library with no cards in it doesn’t make drawing a card an impossible action (see rule 121.3). If an effect divides or distributes something, such as damage or counters, as a player chooses among any number of untargeted players and/or objects, the player chooses the amount and division such that each chosen player or object receives at least one of whatever is being divided. (Note that if an effect divides or distributes something, such as damage or counters, as a player chooses among some number of target objects and/or players, the amount and division were determined as the spell or ability was put onto the stack rather than at this time; see rule 601.2d.)

### Changed
- `feat: "you may" on card effects (608.2d) and Goblin Arsonist` (this commit). `vocabulary::logic::Effect` gains `may: Option<Subject>` (who decides, as the effect is applied) and `object: Option<ArgRef>` (the "that object" slot, `None` everywhere: no `object_from(arg)` builder yet). `BitAnd` propagates both; all 22 full `Effect { .. }` literals list them explicitly. `YOU.may(effect)` is an `#[atomic_delegates]` shell in `src/logic/you.rs` with body `__methods__/you/may.rs` (registered by `just sync-methods`); its doc quotes 603.5 verbatim.
- Real reference card Goblin Arsonist (`{R}`, 1/1, Creature — Goblin Shaman, "When Goblin Arsonist dies, you may have it deal 1 damage to any target") in both crates, with new `GOBLIN` and `SHAMAN` `SubtypeId` constants in `vocabulary/src/constants.rs` (205.3m). Ajani's Pridemate is untouched (current Oracle is mandatory).
- Resolution-time choice: `stack::ResolutionMayState { pending, chooser, decision }` resource (registered on the app) carries the ask while the object stays on the stack. `r608_2_r608_2c_resolve` returns `(take_the_may_answer, ask_for_may, resolve_effects).chain()`: `ask_for_may` uses M1's `PickChoice::from_may(chooser, spell, Some(spell))`; `take_the_may_answer` requires `id == MAY` and `choice.player == chooser`, then takes `may.pending` (M1's `first_queued` rebuilds the grouped may choice with `source: None`, so `choice.source` cannot identify the object). Yes re-emits `stack::Resolution` and applies the effect with its follow-ups; no makes the effect and follow-ups produce nothing and lets 608.2n remove the ability. `r608_2n` skips despawn while the ask is pending.
- Clippy-driven mechanical refactor: the four direct effect writers of the 608.2c system are one `ParamSet<DirectEffectWriters>` (no `#[allow]`, no `lele.toml` change). The registered-system count assertion is 52.
- Red first: `goblin_arsonist_deals_damage_only_if_its_controller_chooses` was added to `r603_6c_r700_4_leaves_the_battlefield.rs` and failed with damage before any may question, then with no resumed effect after the first attempt; it passes now. Gates green: `just check-crate vocabulary`, `just check-crate verdigris-rule-engine`, `just fmt`, full `just t` (1538 passed, 22 skipped; slowest 8.76 s).

### Touched outside the home area
- `crates/vocabulary/src/**` and `crates/vocabulary/__methods__/**` — shared bottom data layer, no branch owns it; all edits are additive (two `Effect` fields, the `YOU.may` builder, two subtype constants, the reference card and its re-exports). No parser edits were needed.
- `crates/rule-engine/src/stack/**`, `crates/rule-engine/__rules__/{r608_2_r608_2c_resolve,r608_2n_graveyard,r603_6c_r700_4_leaves_the_battlefield}.rs`, `crates/rule-engine/__methods__/rules_plugin/**`, `crates/rule-engine/src/effects/__basic__/card_text.rs`, `crates/rule-engine/src/testing/**` — leash-granted by the orchestrator.
- `docs/branch-notes/verdigris-datalog.md` — this entry. No `lele.toml`, `clippy.toml` or justfile change; the lint banner is unchanged.

### Heads-up for other branches
- `logic::Effect` has two new public fields; any downstream crate constructing a full literal must set `may` and `object`. Use struct update (`..effect`) or the card-text builders.
- `vocabulary::constants::{GOBLIN, SHAMAN}` are new public subtype IDs (205.3m/goblin, 205.3m/shaman).
- The engine now asks 608.2d may choices through the M1 `MAY` choice. `first_queued` still merges all may asks of one player; `ResolutionMayState` stores the chooser so a hook may answered in the same window is not mis-attributed. Only one resolution may can be pending at a time (the stack resolves one object).
- `Effect.object` is reserved for a later job that wires "that object" from a hooked event; no behaviour depends on it today.

## 2026-12-03 — Job S1: two decided rules in the repo skills (docs only)

### Agreed with the user
- Rule 1 — effects only attempt. A card effect (and any rule hook's follow-up) writes only `Attempt<E>`; `Resolve<E>` is written by the event pipeline once replacements/restrictions/hooks are done (614, 616); `Did<E>` only by the rule system that performed the action, and only when it succeeded (triggers 603.2 and history read it). Every effect kind is an event with `Attempt -> Resolve -> Did`, including continuous changes (P/T, keyword, colour, set life), so triggers see them and replacements can apply. Effects write through the context writer that fills in `cause` and the 614.5 applied set: never write a message by hand.
- Rule 2 — "may" means the effect produces nothing on "no". An optional effect (`YOU.may(effect)`, 603.5 / 608.2d) or optional hook (103.6 / 616) asks one shared `MAY` pick (`up_to(1)` of one candidate). Yes: the effect, its follow-ups and "if you do ..." apply. No: they produce nothing and the surrounding process continues as if the effect were not there (a resolving ability goes on to its next instruction or leaves the stack; a hooked event happens normally). Tests answer with `p.accept()` / `p.decline()`.
- Goblin Arsonist is the `YOU.may(effect)` example in the Oracle-word map; card text follows current Oracle only (Ajani's Pridemate has no "may").

### Changed
- `docs(skills): effects only attempt; may produces nothing on no` (this commit) — docs only, no code.
  - `.opencode/skills/verdigris-rules-style/SKILL.md` §18 and §19: the two rules in the file's one-line-rule + Good/Bad example + Why style, with CR numbers. Picked rules-style over verdigris-style because the game-action pipeline (`Attempt`/`Resolve`/`Did`, hooks, the shared `MAY` pick) is documented there (SKILL.md §0, `references/ACTING.md` §5/§12, `references/CHANGEABLE_RULES.md` §0/§3); verdigris-style is repo code/test style.
  - `.opencode/skills/verdigris-vocabulary/SKILL.md` §2: `"you may [effect]"` (603.5, 608.2d) → optional effect → `YOU.may(effect)` (Goblin Arsonist), the current-Oracle-only note (Ajani's Pridemate has no "may") and a pointer to rules-style §19.
  - Gate: `just fmt` passes; no crate code touched, hooks run the rest. Report: `.local-run/orchestrator/2026-12-03-last-known-information/report-S1.md`.

### Touched outside the home area
- `.opencode/skills/verdigris-rules-style/**` and `.opencode/skills/verdigris-vocabulary/**` — shared repo skills, no branch owns them; additive docs only. No `verdigris-style` edit.
- `docs/branch-notes/verdigris-datalog.md` — this entry. No code, no `lele.toml`/config change; the "relaxes rules" banner is unchanged.

### Heads-up for other branches
- New effects (including continuous P/T, keyword, colour and set-life changes) must go through the context writer as events; the pipeline, not the effect, writes `Resolve`, and only the performing rule writes `Did` on success. A replacement must be able to catch the event before it happens (614.6) and a trigger must not see it before it happened (603.2).
- Optional effects and optional hooks share the one `MAY` pick: a "no" must not stop the surrounding ability or hooked event, and "if you do ..." is part of what produces nothing.
- `verdigris-style` §3 still says answering a hook has no verb yet and a `choose_may` helper should be added; M1 landed `p.accept()` / `p.decline()`. Left untouched here (outside the leash of this docs job); a later docs job should update that line.

## 2026-12-03 — Option B: one effect executor; `EventTemplate` is gone

### CR quoted (`docs/MagicCompRules-20250919.txt`)
- 104.3a (:339), 103.6a (:307), 608.2c/d/h (:2778/:2780/:2791), 614.5 (:3056), 614.6 (:3059), 616.1g (:3166), 701.19a (:3411), 121.2/121.2a (:1139/:1141), 122.1 (:1173), 613.1e/613.1f/613.4c (:2951/:2953/:2973), 119.5 (:1068), 701.9a/b (:3310/:3312), 701.21a (:3432), 603.5 (:2580).

### Changed
- One representation for results: `terms::Then::Effects(Vec<logic::Effect>)` is the only variant. `From<logic::Effect> for Then` no longer sets `Effect.may` — a bare effect in a hook or replacement is mandatory. Only `card_text::may(then)` and `YOU.may(effect)` set `may`; `card_text::may` defaults the chooser to `HOOKED_PLAYER`. `EventTemplate` and the second executor `event_template_instantiate_ext.rs` are deleted, as are `Then::Events` / `Then::May`.
- `rules::EffectPerformer` is the only executor. It resolves `Subject`, `ArgRef` (including `HOOKED_PLAYER`), `Amount` (`Fixed` / `FromArg`) and `Effect.object`, then walks the effect and its four follow-ups. `EffectOutput::write` is the only writer: it announces `Attempt<E>` with `cause` and the 614.5 applied set, and spawns tokens before naming them in `Attempt<Create>`. `EffectContext` supplies the stack or hooked-event viewpoint; `EffectContext::resolve_subject` is `pub(crate)`.
- Every effect kind is an event (`Attempt -> Resolve -> Did`). New event structs and performers: `ModifyPowerToughness`, `GainKeyword`, `BecomeColor`, `SetLifeTotal`; P/T, keyword, colour and life-total changes now reach triggers and replacements. New `EffectKind` payloads: `PutCounters { kind, amount }`, `LoseTheGame`, `RegenerationApplied`, `BeginTheGameOnTheBattlefield`; `Amount` payloads replace `u32` for draw/mill/lose/gain/discard/damage and `from_arg` builders copy a number from the replaced event.
- Hook `EffectPerformer` defaults `affected` to `HOOKED_PLAYER` for player effects (draw/mill/lose life/gain life/discard) when no subject is written, so `opening_hand_action(may(discard(7)))` keeps the printed words and still affects the player taking the action (CR 103.6).
- B5 fixes: Thought Reflection's fixture had been accidentally duplicated to two `draw(2)` effects (one `draw(2)` is the printed "draw two cards instead"); `AnyEvent::announce_event` no longer splits a multi-card draw before the pipeline, so number-referencing replacements such as Test Painful Lessons see the whole instruction (121.2a) and the pipeline still splits it for per-card replacements afterwards. Eleven rule tests gained one extra frame for the new event hops; no assertion was weakened or deleted.
- Gates green: `just fmt`, `just check-crate vocabulary`, `just check-crate verdigris-rule-engine`, `just check-crate verdigris-parser`, `just lint`, full `just t "" --no-fail-fast` (1562 passed, 22 skipped; slowest 8.9 s, no test over 60 s).

### Touched outside the home area
- `crates/vocabulary/**` (shared bottom layer, additive except the deleted `terms/event_template.rs`) and `crates/rule-engine/**` (`__rules__/`, `src/rules/`, `__methods__/`, `src/testing/`, `src/stack/`, `__legality_rules__/`), leash-granted by the orchestrator. `crates/parser/**` was not edited: `card_text::begin_the_game_with_it_on_the_battlefield()` keeps its name and signature; the parser still compiles and its lint is clean.
- `.opencode/skills/verdigris-rules-style/references/CHANGEABLE_RULES.md`, `.opencode/skills/verdigris-style/SKILL.md` and `verdigris-style/references/RATIONALE.md` — shared repo skills updated to `Then::Effects` / `EffectPerformer` and the new `may` rule. No `lele.toml`, `clippy.toml` or justfile change; the "lele.toml relaxes rules" banner is unchanged.
- `docs/branch-notes/verdigris-datalog.md` — this entry.

### Heads-up for other branches
- `EventTemplate` is gone. Write results as `Then::Effects(vec![..])` or a bare `Effect` with a `card_text` builder; `Then::May` and `Then::Events` no longer exist. Only `card_text::may(..)` / `YOU.may(..)` make an effect optional — a bare effect in `Then` is mandatory.
- `logic::Effect` carries `may: Option<Subject>` and `object: Option<ArgRef>`; use `affected_by(arg)` and `object_from(arg)`. Amount-taking builders use `terms::Amount`, not `u32` (`Amount::Fixed(n)`, `Amount::FromArg(id)`). A full `Effect { .. }` literal must list both new fields.
- New events `ModifyPowerToughness`, `GainKeyword`, `BecomeColor` and `SetLifeTotal` are registered, chained through the 614/616 pipeline and performed by the owning rule; their `Did` is written there. Other kinds (`Sacrifice`, `Regenerate`, `Create`, `AddPhase`, `AddTurn`, `Destroy`, `PutCounters`) still have no `Did` writer — a trigger on those events cannot fire yet.
- Parser impact: builder names/signatures are unchanged, but `Then`/`EventTemplate` no longer exist in the vocabulary — a parser change that constructs a replacement must use `card_text` effect builders, not templates. Datalog/legality code needs no change (`Hooked<OpeningHandAction>` and `PickChoice` are unchanged).
- Frame timing: the new event hop makes continuous effects and replacement results observable one frame later. Tests that assert immediately after a priority rotation use `game.tick()` for the extra frame; `pass_priority_all()` does nothing when no player still has priority.

## 2026-12-03 — Job D1: performed actions write Did (sacrifice, destroy, counters, tokens, regeneration, phases, turns)

### CR quoted (`docs/MagicCompRules-20250919.txt`)
- 701.8a/b/c (:3302/:3304/:3306), 701.19a (:3411), 701.21a (:3432); 122.6 (:1201), 701.7a (:3294), 500.7 (:2118), 500.8 (:2120) quoted in the owning rule files. 702.12b, 701.8c and 701.19 prevent `Resolve<Destroy>`, so no `Did<Destroy>` is written for an indestructible or regenerated permanent.

### Changed
- `fix(rule-engine): performed actions write Did (sacrifice, destroy, counters, tokens, regeneration, phases, turns)` (this commit). Seven performers gained a `MessageWriter<Did<E>>` and write `Did<E>` only after performing: `sacrifice_permanent` (`__rules__/r701_21a_sacrifice.rs:118`), `r701_8a_destroy` (`:38`), `r122_6_put_counters` (`:25`), `r701_7a_create_tokens` (`:25`), `r701_19a_regenerate` (`:36`), `r500_8_add_phases` (`:18`), `r500_7_extra_turns` (`:26`). No message registration or pipeline change: `EventRegistrationExt::register` already adds `Did<E>` and `record_did::<E>` for every event.
- `r701_8a_destroy.rs` now quotes 701.8b and 701.8c under `# See also` (destroy means put into graveyard; regeneration replaces a destruction event).
- New test helper `MockGame::did_rows::<E>()` (shell `src/testing/__app__/mock_game.rs:147`, body `__methods__/mock_game/did_rows.rs`, registered in `__methods__/mock_game/mod.rs`) reads the `GameHistory` rows for an event id. Red first: one existing test per behaviour group gained a `did_rows` assert; the 7 asserts failed before the writers and pass after. Full `just t` green: 1563 passed, 22 skipped, slowest 8.806 s. `just check-crate verdigris-rule-engine`, `just fmt`, `just lint` green.
- Report: `.local-run/orchestrator/2026-12-03-last-known-information/report-D1.md`.

### Touched outside the home area
- `crates/rule-engine/__rules__/**`, `crates/rule-engine/src/testing/**` and `crates/rule-engine/__methods__/mock_game/**` — owned by `verdigris-rule-engine`, leash-granted by the orchestrator for this job. No change to `crates/vocabulary/**`, `crates/parser/**`, or any legality path.
- `docs/branch-notes/verdigris-datalog.md` — this entry. No `lele.toml`, `clippy.toml` or justfile change; the "lele.toml relaxes rules" banner is unchanged.

### Heads-up for other branches
- Triggers can now read `Did<Sacrifice>`, `Did<Destroy>`, `Did<PutCounters>`, `Did<Create>`, `Did<Regenerate>`, `Did<AddPhase>` and `Did<AddTurn>`. Fixtures that want a trigger word on one of these need its definition and owning trigger rule first; no trigger reads them today.
- `LoseGame`, `WinGame`, `Counter`, `Exile`, `Mill`, `LoseLife`, `RegenerationApplied` and `BeginTheGameOnTheBattlefield` still have no `Did` writer (see report-D1). `Did<Destroy>` / `Did<Sacrifice>` are written when the burial is announced, so a replacement sending that burial to exile would still leave the row; no fixture exercises that combination.
- `MockGame::did_rows::<E>()` is the shared way to assert a `Did` occurred; it returns the `HappenedRow`s of `GameHistory` for `E::ID`.

## 2026-12-03 — Job D1 follow-up: the remaining performed actions write Did

### CR quoted (`docs/MagicCompRules-20250919.txt`)
- 104.1 (:325), 104.2 (:327), 104.3 (:337), 701.6a (:3288), 701.13a (:3361), 701.17a (:3389), 119.3 (:1060), 701.19a (:3411), 103.6a (:307); 701.8a (:3302), 701.21a (:3432) and 614.6 (:3059) in the destroy/sacrifice gap notes.

### Changed
- `fix(rule-engine): the remaining performed actions write Did` (this commit). Eight performers gained a `MessageWriter<Did<E>>`: `r104_3_lose_the_game` (`:23`), `r104_2_win_the_game` (`:19`), `r701_6a_counter` (`:32`), `r701_13a_exile` (`:37`), `r701_17a_mill` (`:41`), `r119_3_life_loss` (`:41`, `amount > 0`), `effects::RegenerationShield::applied` (`r701_19a_regenerate.rs:77`), `r103_6a_begin_the_game_on_the_battlefield` (`:26`). No registration or pipeline change; `EventRegistrationExt` already registered `Did<E>`/`record_did::<E>` for every event.
- Red first: one assert in an existing test per event (8 tests); `WinGame`/`LoseGame` assert the `Did` message instead of a history row because 104.1 ends the game before `RuleSet::Cleanup` records history. Full `just t`: 1563 passed, 24 skipped, slowest 8.858 s. `just check-crate verdigris-rule-engine`, `just fmt`, `just lint` green.
- Known gap recorded, not changed: `Did<Destroy>` / `Did<Sacrifice>` are still written when burial is announced. `r701_8a_destroy.rs` and `r701_21a_sacrifice.rs` now carry `# Notes` quoting 701.8a / 701.21a and 614.6 with the Leyline of the Void replacement case, plus two `#[ignore]` scenario tests that reach exile and fail only on the missing `Did` assert. Report: `.local-run/orchestrator/2026-12-03-last-known-information/report-D1.md`.

### Touched outside the home area
- `crates/rule-engine/__rules__/**` only — owned by `verdigris-rule-engine`, leash-granted by the orchestrator. No vocabulary, parser, legality, config or skill edit.
- `docs/branch-notes/verdigris-datalog.md` — this entry. "lele.toml relaxes rules" banner unchanged.

### Heads-up for other branches
- Every event the engine performs now has a `Did` writer except the two known-gap cases above. Triggers still need their definition and trigger rule to read `Did<E>`; no trigger reads `Did<LoseGame>`, `Did<WinGame>`, `Did<Counter>`, `Did<Exile>`, `Did<Mill>`, `Did<LoseLife>`, `Did<RegenerationApplied>` or `Did<BeginTheGameOnTheBattlefield>` today.
- A `Did` produced in the frame that ends the game has no history row (`RuleSet::Cleanup` is disabled by `GameEnded`); read `Messages<Did<E>>` in such tests.
- The destroy/sacrifice-gap tests are `#[ignore]`; run them with `just t "leyline_of_the_void_exiles_the" --run-ignored only` to see the recorded difference. Do not change the writers until the user answers the orchestrator's CR question.

## 2026-12-03 — Job P1: the parser reads Perilous Myr and Goblin Arsonist

### CR quoted (`docs/MagicCompRules-20250919.txt`)
- 700.4 (:3217) "dies" is put into a graveyard from the battlefield; 603.10/603.10a (:2621/:2623) leaves-the-battlefield triggers look back; 614.6 (:3059) a replaced event never happens (Leyline of the Void); 613.1e/613.4c (:2951/:2973) layers.
- 205.3m (:1434) lists Myr, Goblin and Shaman as creature types; 115.4 (:850) "any target"; 120.2/120.3 (:1086/:1092), 119.2 (:1058) damage to a player; 603.2c (:2550), 603.3d (:2575) trigger once / target on the stack.
- 603.5 (:2580), 608.2d (:2780), 608.2a (:2772) optional ("may") effects choose when the ability resolves.

### Changed
- `feat(parser): Perilous Myr and Goblin Arsonist` (this commit). Both cards' current Oracle lines were added to `crates/parser/tests/data/oracle_fixture_cards.json` (:169, :283) and to `GREEN` in `crates/parser/tests/fixtures_are_the_oracle.rs` (:4, :39-40, :51) before the parser work; the first run failed with "Perilous Myr parses: ... unparsed text at offset 0", then passed after the grammar work.
- The parser now knows the three missing subtypes: `KNOWN_SUBTYPES` in `crates/parser/__methods__/oracle_card/card_shell.rs:15-22` adds Goblin, Myr and Shaman; `MYR` was added as `terms::SubtypeId("205.3m/myr")` in `crates/vocabulary/src/constants.rs:71` and `.subtype(MYR)` to the Perilous Myr fixture (`crates/vocabulary/src/testing/__fixtures__/cards/perilous_myr.rs:6`) — its real type line is "Artifact Creature — Myr".
- New ability-line grammar: `damage_phrase` parses "N damage to <filter>." into `THIS.deals(damage(N)).to(target(1, filter))` (`__methods__/ability_line/damage_phrase.rs:10`), `it_deals` adds the "it deals " prefix (`:8`) and `you_may_have_it_deal` adds "you may have it deal " and wraps the effect in `YOU.may` (`:9-12`); both are dispatched from `this_effect.rs:11-12`. Shells are in `src/grammar/ability_line.rs:38-43`. No new event, definition, filter, condition or effect kind: the two abilities reuse `DIES`, `damage`, `any_target` and `YOU.may`.
- Gates: `just check-crate verdigris-parser`, `just check-crate vocabulary`, `just fmt`, full `just t` (1567 passed, 24 skipped; slowest 9.638 s, no test over 60 s). Report: `.local-run/orchestrator/2026-12-03-last-known-information/report-P1.md`.

### Touched outside the home area
- `crates/parser/**` — owned by `verdigris-parser`; path ownership lifted for this job by the orchestrator (docs/WORKFLOW.md rule 1). No change to `CardDefinition` or the types the rule engine reads: only the parser's Oracle-text grammar and its test data.
- `crates/vocabulary/src/constants.rs` and `crates/vocabulary/src/testing/__fixtures__/cards/perilous_myr.rs` — shared bottom layer, one additive subtype constant and one `.subtype(MYR)` on an existing fixture. No rule-engine prelude change was needed: the parser imports `vocabulary::prelude::{GOBLIN, MYR, SHAMAN}`.
- `docs/branch-notes/verdigris-datalog.md` — this entry. No `lele.toml`, `clippy.toml` or justfile change; the "lele.toml relaxes rules" banner is unchanged.

### Heads-up for other branches
- `verdigris-parser`: the ability-line grammar now has three more atomic methods under `__methods__/ability_line/`; if you move or rename them, update `this_effect.rs` and the methods index. `you may have it deal ...` is the first `YOU.may(...)` the parser emits.
- The Perilous Myr reference card now carries the Myr subtype; any card that filters on creature types sees it. Goblin Arsonist's reference already had GOBLIN/SHAMAN and is unchanged.
- The engine already models these abilities (`when(THIS.provided(DIES), ...)` with a damage effect and an optional effect); no rule-engine change was made and no CR difference was recorded.

## 2026-12-03 — Job D3: destroyed or sacrificed into exile still counts (701.8b, 614.6)

### CR quoted (`docs/MagicCompRules-20250919.txt`)
- 701.8a (:3302), 701.8b (:3304), 701.21a (:3432), 614.6 (:3059), 700.4 (:3217). Orchestrator ruling: destroy/sacrifice is the action (cause), the graveyard is only its default destination; a Leyline of the Void exile replaces the destination, not the action, so `Did<Destroy>` / `Did<Sacrifice>` are still written and the permanent does not die.

### Changed
- `test(rule-engine): destroyed or sacrificed into exile still counts (701.8b, 614.6)` (this commit). No producer code changed — the two existing writers were already CR-correct. The two D2 `#[ignore]` gap tests are now real tests: `leyline_of_the_void_exiles_the_destroyed_creature_that_still_records_did_destroy` (`__rules__/r701_8a_destroy.rs:117`, now uses Spore Crawler + Lightning Bolt in library) and `leyline_of_the_void_exiles_the_sacrificed_creature_that_still_records_did_sacrifice` (`__rules__/r701_21a_sacrifice.rs:227`, now uses Perilous Myr). Both assert exile, no graveyard, a `Did` row for the permanent, and that no dies trigger fires (no draw / no `TARGET` choice or damage). The two `# Notes` gap texts were replaced by short notes quoting 701.8b + 614.6 + 700.4 explaining why `Did` is written at the burial announcement.
- Both tests had been red under D2's `.all(!=)` assert; flipping to the CR answer `.any(==)` made them green on the first focused run (2/2), so no engine fix was needed. Full `just t`: 1569 passed, 22 skipped (down from 24 because the two tests now run), slowest 8.916 s. `just check-crate verdigris-rule-engine` and `just fmt` green; `just fmt` needed one `cargo fmt --all` reflow of a doc-comment line. Report: `.local-run/orchestrator/2026-12-03-last-known-information/report-D3.md`.

### Touched outside the home area
- `crates/rule-engine/__rules__/{r701_8a_destroy,r701_21a_sacrifice}.rs` — owned by `verdigris-rule-engine`, leash-granted by the orchestrator. No vocabulary, parser, legality, config or skill edit.
- `docs/branch-notes/verdigris-datalog.md` — this entry. "lele.toml relaxes rules" banner unchanged (8 entries).

### Heads-up for other branches
- The destroy/sacrifice `Did` writers stay where D1 put them, at the burial announcement. Do not move them to a `Did<PutIntoGraveyard>` confirmation: 701.8b defines destroy by its cause and 614.6 says the replaced event is a modified event, so exile does not cancel the destroy/sacrifice.
- `DIES` checks the graveyard (`crates/vocabulary/src/definitions/dies.rs:8-12`), so a Leyline exile correctly fires no dies trigger; the two new tests exercise that with real Spore Crawler and Perilous Myr fixtures.
- The two tests are no longer `#[ignore]`; the skip count is 22, not 24.

## 2026-12-03 — Job S2: rules questions are looked up, not asked (docs only)

### Agreed with the user
- Rules questions (how an MTG rule works, current Oracle text) are never asked to the user. Settle them from `docs/MagicCompRules-20250919.txt` or online (Scryfall / Gatherer rulings), cite the rule or source, and continue. Only design/naming choices go to the user.

### Changed
- `docs(skills): rules questions are looked up, not asked` (this commit) — docs only, no code. One short rule appended to `.opencode/skills/verdigris-vocabulary/SKILL.md` §3 step 1 (the mandatory rules check), so the lookup/cite/continue duty sits where the check is already described. No CR quote needed: this decides workflow, not game behaviour. Gate: `just fmt` passes; no crate code touched, hooks run the rest.

### Touched outside the home area
- `.opencode/skills/verdigris-vocabulary/SKILL.md` — shared repo skill, no branch owns it; additive docs only.
- `docs/branch-notes/verdigris-datalog.md` — this entry. No `lele.toml`, `clippy.toml` or justfile change; the "relaxes rules" banner is unchanged.

### Heads-up for other branches
- When a plan or job needs a CR answer (including current Oracle text, e.g. Hateflayer's 5/5 and "This creature"), look it up and cite it rather than asking the user. Naming and design choices still need approval.

## 2026-12-03 — Job H1: an effect amount can be a characteristic, read with last known information

### CR quoted (`docs/MagicCompRules-20250919.txt`)
- 608.2h (:2791): an effect that requires information from a specific object, including the source of the ability itself, uses that object's current information if it is in the expected public zone, otherwise its last known information.
- 113.7a (:800): an ability exists on the stack independently of its source; a source that has left the zone is read through its last known information.
- 120.1 (:1082): an object that deals damage is the source of that damage.

### Agreed with the user
- `terms::Amount::Characteristic(terms::CharacteristicOf)` is the approved name for an effect amount read from a characteristic at application time. `card_text::damage` is widened to `impl Into<Amount>` (from `u32` and from `CharacteristicOf`), so `THIS.deals(damage(power().of(THIS))).to(target(1, any_target()))` reads like the card.
- `rules::characteristic_amount` is the approved name for the pure read of a characteristic's `u32` value (LKI-first through `Rules::characteristics`). No `AbilityOnStack` rename here (job R1).

### Changed
- `feat: an effect amount can be a characteristic, read with last known information` (this commit).
  - Vocabulary (job 1): `Amount::Characteristic(CharacteristicOf)` (`terms/amount.rs`); `Damage` and `DealsDamage` now hold an `Amount` (`terms/rule_damage.rs`, `terms/effect_deals_damage.rs`) and `card_text::damage` takes `impl Into<Amount>` (`card_text/conditions.rs`) — the builder is no longer `const` because the conversion is not const. `derive_more::From` supplies `From<u32>` and `From<CharacteristicOf>`. The parser's numeric-only `damage(N)` call sites keep compiling unchanged.
  - Rule engine (job 2): `Rules::characteristic_amount` (shell `__methods__/rules/characteristic_amount.rs`, `src/rules/rules.rs`) resolves the `CharacteristicOf` subject through the context event (`THIS` = the ability's source object, falling back to `context.source` for replacement/hook contexts) and reads `answers.characteristics(entity)`, which is LKI-first; negative P/T clamp to 0. `EffectPerformer`'s `amount` closure (`__methods__/effect_performer/perform.rs`) delegates `Amount::Characteristic` to it. `src/rules/mod.rs` needed no edit: `CharacteristicOf` was already re-exported and the new item is a method.
  - Red first (each run once): vocabulary `logic/effect.rs::test_usage` gained `THIS.deals(damage(power().of(THIS))).to(any_target)` — RED `expected u32, found CharacteristicOf` and `no variant Amount::Characteristic`; green after job 1. Performer `perform.rs::test_usage` gained a Test Last Stand scenario (printed 3/3, Disfigure makes it 1/1, Lightning Bolt moves it to the graveyard, then an `AbilityContext` event names the moved entity and `power().of(THIS)` is read) — RED `left: 0, right: 1` against the temporary zero arm; green after job 2. `logic/dealt.rs::test_usage` and the three other performer test closures were widened to the new variant; no assertion was weakened.
  - Gates: `just check-crate vocabulary`, `just check-crate verdigris-rule-engine`, `just fmt`, full `just t`. Report: `.local-run/orchestrator/2026-12-03-last-known-information/report-H1.md`.

### Touched outside the home area
- `crates/vocabulary/src/**` — shared bottom data layer; additive (`Amount` variant, two newtype inner types, widened `damage`), one test updated for the new type.
- `crates/rule-engine/__methods__/**` and `crates/rule-engine/src/rules/rules.rs` — owned by `verdigris-rule-engine`, leash-granted by the orchestrator for this job. No legality path, `__rules__/` system, game action, `lele.toml`, `clippy.toml`, justfile or verdigris-lint change.
- `docs/branch-notes/verdigris-datalog.md` — this entry. The "lele.toml relaxes rules" banner is unchanged (8 entries for rule-engine, 5 for vocabulary).

### Heads-up for other branches
- `Damage(pub u32)` and `DealsDamage(pub u32)` are now `Amount` newtypes; any caller constructing them directly must wrap in `Amount::Fixed(n)`. Callers of `card_text::damage(n)` or `THIS.deals(damage(n))` are unchanged.
- `Amount` has a third variant: an exhaustive `match` on it needs a `Characteristic` arm (production code should delegate to `Rules::characteristic_amount`, not read characteristics directly).
- No card fixture and no parser change: the Hateflayer fixture (shape B), activation action, 602.2 rule and parser grammar remain jobs H3–H7. This job only makes "damage equal to its power" expressible and read with LKI.

## 2026-12-03 — Job H3: activation costs, effect activated abilities, Hateflayer (shape B)

### CR quoted (`docs/MagicCompRules-20250919.txt`)
- 602.1 (:2499) / 602.1a (:2501): an activated ability has a cost and an effect, written "[Cost]: [Effect.]"; the cost is everything before the colon and is paid by the activator.
- 107.6 (:515) and 701.26a/b (:3501/:3503): "{Q}" means "Untap this permanent"; an untapped permanent cannot be untapped again, and a creature needs continuous control since its most recent turn began. 605.1a (:2668) / 605.5a (:2690): a targeted ability is not a mana ability, so Hateflayer's ability uses the stack.
- Verbatim CR quotes live in `crates/vocabulary/src/terms/{activated_ability,activation_cost,permanent_activation}.rs`, under `# See also`: `LELECORE015` forbids doc comments in `src/card_text/` and `VRDG003` checks quoted rule text against the file name.

### Agreed with the user
- Shape B: `activated(cost![2, R] & untap(), effect)`; `untap()` returns `terms::PermanentActivation::Untap`; `impl BitAnd<PermanentActivation> for logic::Cost` returns `terms::ActivationCost` (no `ActivationPart` type). `From<logic::Cost> for ActivationCost` keeps `activated(cost![1], ..)`. Other names follow plan-H §7; the `AbilityOnStack` rename was already in `83b1612e`.

### Changed
- `feat(vocabulary): activated abilities with costs ({Q}) and Hateflayer` (this commit).
  - `terms::ActivationCost` becomes `{ mana: logic::Cost, permanent: Option<PermanentActivation> }`; `terms::ActivatedAbility` becomes `enum { Mana { cost, produces }, Effect { cost, effect } }`. `Effect.effect` is `Box<logic::Effect>`: clippy `-D warnings` rejects the 572-byte variant (`large_enum_variant`) and `#[allow]` needs user approval.
  - `card_text::untap`, `card_text::activated`, `tap_add` rebuilt as `Mana` with `Tap` (no longer `const fn`, since `Cost::default()`/`From` are not const), `logic::Cost: BitAnd<PermanentActivation>` with its body in `__methods__/cost/bit_and_bitand_permanent_activation.rs`, subtype `ELEMENTAL`, and bare prelude names for fixtures.
  - Hateflayer fixtures in both crates, printed order (5/5 Elemental, wither, `{2}{R}, {Q}` damage equal to power to any target), re-exported and in `REFERENCE_CARDS`/`ALL_CARDS`. No all-cards test broke, so it was not kept out.
  - Mechanical consumer fixes: `has_mana_ability`, `activated_abilities` (`.copied()` → `.cloned()`), `r605_3a`, `r305_6` now match the `Mana` variant; parser untouched (`tap_add` call sites still compile).
  - Red first: a `card_text/abilities.rs::test_usage` asserting the new builder failed with "no `activated`", "no `PermanentActivation`", "cannot find function `untap`", "expected struct, found enum" and "ambiguous associated type"; green after the implementation. `LELE045` bans tests under `src/card_text/`, so the permanent assertion moved to `__methods__/card_definition/activated_abilities.rs::test_usage`; no config change.
  - Gates: `just check-crate vocabulary`, `just check-crate verdigris-rule-engine`, `just check-crate verdigris-parser`, `just fmt`, `just lint`, full `just t` (1571 passed, 22 skipped; slowest 9.324 s). Report: `.local-run/orchestrator/2026-12-03-last-known-information/report-H3.md`.

### Touched outside the home area
- `crates/vocabulary/src/**`, `crates/vocabulary/__methods__/**` — shared bottom layer; additive types/builders plus the reshaped `ActivatedAbility`/`ActivationCost` (every downstream consumer was fixed mechanically), two new fixtures and one subtype constant.
- `crates/rule-engine/__rules__/{r305_6_basic_land_mana_ability,r605_3a_mana_abilities}.rs` and `crates/rule-engine/src/abilities/mod.rs` — owned by `verdigris-rule-engine`, compile-only fixes; no legality path, game action, card effect or rule change.
- `docs/branch-notes/verdigris-datalog.md` — this entry. No `lele.toml`, `clippy.toml` or justfile change; the "lele.toml relaxes rules" banner is unchanged (8 entries for rule-engine, 5 for vocabulary).

### Heads-up for other branches
- `ActivatedAbility` is an enum; reading `.produces` or `.cost` directly no longer compiles. Use `matches!(ability, ActivatedAbility::Mana { cost, produces })` and `cost.permanent` (`Some(Tap)`/`Some(Untap)`/`None`). `ActivatedAbility` is no longer `Copy` (use `.cloned()`); `Effect` is boxed in the `Effect` variant.
- `tap_add` is a plain `fn` now, and `ActivationCost::from(logic::Cost)` has no permanent symbol. `card_text::activated` boxes the effect for callers.
- The Hateflayer reference card is now in every all-cards registry; the engine does not yet activate non-mana abilities (jobs H4–H7), and the parser still cannot parse `{Q}`, keyword lines or non-numeric damage. Haste's 702.10c waiver for `{Q}` is still a gap.

## 2026-12-03 — Job H4: activating a non-mana ability (602.2)

### CR quoted (`docs/MagicCompRules-20250919.txt`)
- 602.2 (:2512), 602.2a (:2514), 602.2b (:2516): announce the ability, put it on the stack as a
  non-card object controlled by the activator, then follow 601.2b–i (the activation cost is the
  mana-cost analog); an illegal activation returns to the moment before it began.
- 107.6 (:515), 302.6 (:1625), 602.5a (:2528): `{Q}` means "Untap this permanent"; an already
  untapped permanent can't pay it, and a creature needs continuous control since its turn began.
- 117.3c (:1209): the activator keeps priority. Quoted verbatim on the new rule system; 601.2g/h
  (:2457/:2459) and 702.10c (:3918) are recorded as gaps under `# Notes`.

### Agreed with the user
- Approved names used as given: `Action::ActivateAbility { source }`,
  `Rejected::CannotActivateAbility { permanent }`, `TestAbility::Activated { source }`, and the
  renamed `stack::AbilityOnStack` on-stack instance. `TestCard::activated_ability()` is the test
  handle builder.
- Jobs 4 and 5 are one commit (11 files including these notes, ≤ ~12). No new public name beyond
  the approved list; no vocabulary change.

### Changed
- `feat(rule-engine): activate non-mana abilities (602.2)` (this commit).
  - New `__rules__/r602_2_activate_ability.rs`: on `ActivateAbility` by the priority holder who
    controls the permanent, requires an `Effect` activated ability, `{Q}` tapped / `{T}` untapped,
    and no summoning sickness for either symbol; spawns `AbilityOnStack { source, effect,
    controller }` into the stack zone and removes `Tapped` for `{Q}`. Registered in `__rules__/mod.rs`
    and the `PriorityAction` set (nested `.chain()` with `r605_3a` to stay under Bevy's 20-system
    tuple limit; system-count assertion 31 → 32).
  - Targets are handled by reusing `r603_3d` unchanged: its query is `Added<AbilityOnStack>`,
    already generic over triggered and activated instances. No duplication or generalisation edit.
  - Action plumbing: `actions/action.rs`, `actions/__basic__/messages.rs`,
    `testing/__app__/test_ability.rs`, `testing/__app__/test_card.rs`, `__methods__/mock_game/play.rs`,
    plus the exhaustive-match ignore arms in `__methods__/mock_game/assert_legal_actions_agree.rs`
    and `testing/__app__/mock_game.rs`.
  - Red first: the new rule tests failed with "no variant named ActivateAbility", "no variant
    named CannotActivateAbility" and "no method named activated_ability" before the plumbing;
    green after it. Gates: `just check-crate verdigris-rule-engine`, `just fmt`, `just lint`, full
    `just t` (1573 passed, 23 skipped; slowest 9.421 s). Report:
    `.local-run/orchestrator/2026-12-03-last-known-information/report-H4.md`.

### Touched outside the home area
- `crates/rule-engine/src/actions/**`, `src/testing/**`, `__rules__/**` and
  `__methods__/{mock_game,rules_plugin}/**` — owned by `verdigris-rule-engine`, leash-granted by
  the orchestrator for this job. All legality paths (`__legality_rules__/`, `src/legality/`,
  `__methods__/datalog_legality/` except the existing ignore arm in `assert_legal_actions_agree.rs`)
  and all vocabulary/parser/UI files are unchanged.
- `docs/branch-notes/verdigris-datalog.md` — this entry. No `lele.toml`, `clippy.toml` or justfile
  change; the "lele.toml relaxes rules" banner is unchanged (8 entries for rule-engine, 5 for
  vocabulary).

### Heads-up for other branches
- `Action` and `Rejected` gained variants: exhaustive matches in other crates need an
  `ActivateAbility` / `CannotActivateAbility` arm. `TestAbility::Activated` is the handle for
  non-mana abilities; `Only` stays mana-inference-only in `mock_game::play`.
- **Mana is not paid yet.** `ActivationCost.mana` is neither checked nor consumed; a Hateflayer
  ability can be stacked with an empty pool. Job 6 (601.2g/h generalisation) owns payment and its
  rejection. Don't add a resolution test for this ability before that job.
- `{Q}` payment removes `Tapped` directly (mirroring `r605_3a`'s `{T}`): the `Attempt<Untap>`
  pipeline is registered only for the untap step.
- Datalog `legal_actions` does not list `ActivateAbility` (no `Activate` event exists) and the
  agreement helper ignores it, as it already ignores mana activation; this is reported, not faked.
- The tapped-and-sick 302.6 rejection test is `#[ignore]` because no fixture or effect can tap a
  summoning-sick creature through player actions. Haste's 702.10c waiver also remains a gap;
  skip count is 23, not 22.

## 2026-12-03 — Job H5: activated abilities pay their costs (602.2b, 601.2g–h)

### CR quoted (`docs/MagicCompRules-20250919.txt`)
- 602.2 (:2512) / 602.2b (:2516): activation follows 601.2b–i, and the activation cost is the
  analog of a spell's mana cost. 601.2g (:2457) allows mana abilities before costs are paid;
  601.2h (:2459) pays the total cost in any order, with no partial or unpayable payments. An
  illegal activation returns to the moment before it began.
- 701.26b (:3503) / 107.6 (:515): `{Q}` means "Untap this permanent". Quoted verbatim under
  `# Notes` in both `r602_2_activate_ability.rs` and `r701_26b_untap.rs`: because `r605_3a` pays
  `{T}` directly too, both cost symbols stay direct rather than becoming a one-off event user.

### Changed
- `feat(rule-engine): activated abilities pay their costs (602.2b, 601.2g-h)` (this commit).
  - New public `stack::UnpaidCost { mana, permanent }` marks any spell **or** ability whose cost
    is due; `r601_2c_targets` inserts it for targeted and untargeted spells, and `r602_2` for an
    activated ability at announcement (announce/targets still precede payment).
  - `r601_2g`/`r601_2h` now query that one marker instead of `CastingStage`: on payment they clear
    it (and `CastingStage`, so cast triggers still fire for spells only); if unpayable, an ability
    is despawned, its `{Q}` permanent re-tapped and `CannotActivateAbility` written, while a spell
    still returns to hand with `CannotPay`.
  - `r119_4_r119_8_pay_life` clears the marker when life pays a phyrexian cost, and
    `zones::move_object` strips it from the moved-from entity. Full-suite RED caught the missing
    pair: Gut Shot left a stale marker on the old entity and was moved to hand twice.
  - Red first: extending `a_tapped_hateflayer_puts_its_ability_on_the_stack_and_untaps` with an
    empty-pool assert failed on `ManaPool { red: 1, colorless: 2 }`, and the new
    `an_unpayable_activation_is_illegal_and_leaves_the_permanent_tapped` failed with `unwrap_err()`
    on `Ok(())`. Green after the implementation. 50/50 `r601_2` and 3/3 `r119_4` tests pass.
  - Gates: `just check-crate verdigris-rule-engine`, `just fmt`, `just lint`, full `just t`
    (1574 passed, 23 skipped; slowest 9.114 s). Report:
    `.local-run/orchestrator/2026-12-03-last-known-information/report-H5.md`.

### Touched outside the home area
- `crates/rule-engine/src/stack/__basic__/components.rs`, `src/stack/mod.rs`, `src/zones/move_object.rs`
  and `__rules__/{r601_2c_targets,r119_4_r119_8_pay_life,r701_26b_untap}.rs` — owned by
  `verdigris-rule-engine`, leash-granted by the orchestrator for this job. The two payment systems
  and `r602_2` are rule files in the same area. No legality path, vocabulary, parser or UI edit.
- `docs/branch-notes/verdigris-datalog.md` — this entry. No `lele.toml`, `clippy.toml` or justfile
  change; the "lele.toml relaxes rules" banner is unchanged (8 entries for rule-engine, 5 for
  vocabulary).

### Heads-up for other branches
- New public type `stack::UnpaidCost { mana: cards::Cost, permanent: Option<PermanentActivation> }`:
  it lives on the stack object between 601.2c/602.2a and 601.2h, and is removed on payment or by
  `zones::move_object`. `CastingStage` remains spell-only (cast triggers read its removal).
- A targeted ability is paid one frame after announcement, when the target answer is processed;
  `r603_3d` still owns targeting for both triggered and activated instances.
- `{T}` and `{Q}` costs still bypass `Attempt<Untap>`/`Attempt<Tap>`; a "whenever ... becomes
  untapped" trigger does not fire for either. This is intentional consistency, recorded in both
  rules' `# Notes`, not a one-off shortcut.
- Phyrexian activation costs are still not paid in life: `r119_4` only handles spells with a
  `CastingStage`. No ability fixture with a phyrexian cost exists yet.

## 2026-12-03 — Job H6: Hateflayer's last-known power as -1/-1 counters (702.80b)

### CR quoted (`docs/MagicCompRules-20250919.txt`)
- 702.80b (:4531): an object that changes zones before an effect makes it deal damage uses its
  last known information to determine whether it had wither. 702.80a (:4529) puts that many
  -1/-1 counters on the creature instead of marking damage; 702.80c (:4533) says the rules work
  from any zone.
- 608.2h (:2791): an effect reads the source's current information if it is in the expected zone,
  otherwise its last known information; 113.7a (:800) adds that the source can still perform the
  action after it stops existing. 608.2b (:2774) covers illegal targets; 704.5f (:5407) buries a
  creature with toughness 0 or less. No rule text changed.

### Changed
- `test(rule-engine): Hateflayer deals its last known power as -1/-1 counters (702.80b)` (this
  commit, tests only). Extended `__rules__/r602_2_activate_ability.rs`'s Hateflayer activation
  test to resolve the ability against Sphinx of the Second Sun: five -1/-1 counters, Sphinx at
  1/1, zero damage marked, and a `Did<PutCounters>` row with amount 5 — proving "counters, not
  damage". Added `hateflayer_deals_its_last_known_power_as_wither_counters_when_destroyed_in_response`
  (P2 kills Hateflayer with Murder after activation; the dead source still puts five counters from
  LKI) and `a_pumped_hateflayer_deals_its_last_known_power_as_wither_counters_after_dying`
  (Giant Growth first; `Did<PutCounters>` amount 8 from the frozen 8/8 source).
- Checked before choosing this location: `r120_3e_damage_to_a_creature.rs:89-139` already asserts
  LKI wither for combat damage (Sickle Ripper dies to Giant Spider), but has no activation;
  `r608_2_r608_2c_resolve.rs:299-364` resolves only cast spells and a triggered ability. Neither
  can express "activate → response kill source → resolve", so plan-H §5 job 7's fallback location
  (`r602_2`) was used. No existing test's assertion was weakened.
- Gates: `just check-crate verdigris-rule-engine`, `just fmt`, and full `just t` (1576 passed,
  23 skipped; slowest 8.936 s). Report:
  `.local-run/orchestrator/2026-12-03-last-known-information/report-H6.md`.

### Touched outside the home area
- `crates/rule-engine/__rules__/r602_2_activate_ability.rs` — owned by `verdigris-rule-engine`,
  leash-granted by the orchestrator for this job. No production code, vocabulary, parser, UI,
  legality path, `lele.toml`, `clippy.toml` or justfile change; the "lele.toml relaxes rules"
  banner is unchanged.
- `docs/branch-notes/verdigris-datalog.md` — this entry.

### Heads-up for other branches
- LKI wither already works end-to-end: no engine change was needed for 702.80b/608.2h/113.7a.
  The pump variant proves `characteristics()` freezes the *effective* power (+3/+3), not just the
  printed 5.
- Scenario 3 (608.2b: kill the *target* in response) hit the 3-run red cap on its new test. The
  last run reached "Sphinx died" but left one object on the stack. Removed the unverified test;
  ranked hypotheses and all three run errors are in report-H6.md. Re-run with a fresh cap before
  adding it.

## 2026-12-03 — Job H6b: activated ability with an illegal target does nothing (608.2b)

### CR quoted (`docs/MagicCompRules-20250919.txt`)
- 608.2b (:2774): the targets are checked as the spell or ability resolves; a target no longer in
  the zone it was targeted in is illegal, and if all targets are illegal the spell or ability is
  removed from the stack and does nothing. 400.7 (:1945): an object that changed zones is a new
  object with no memory of its previous existence. 115.1c (:840): an activated ability is targeted
  when it uses "target"; 113.7a (:800) lets the dead source still perform the action, but does not
  keep its target legal. 404.3 (:2029) lets the owner arrange cards put into one graveyard at the
  same time. No rule text changed.

### Changed
- `test(rule-engine): an activated ability with an illegal target does nothing (608.2b)` (this
  commit, test only). Re-added scenario 3 to `__rules__/r602_2_activate_ability.rs` as
  `hateflayer_ability_does_nothing_when_its_target_dies_in_response`: P1 activates Hateflayer
  targeting Sphinx, P2 responds with Murder on Sphinx, the Sphinx and Murder enter P2's graveyard,
  P2 answers the 404.3 order choice, then all players pass. The ability fizzles under 608.2b:
  Sphinx is in the graveyard, the stack is empty, there is no `Did<PutCounters>`, Hateflayer is
  still on the battlefield, and P1's `{2}{R}` is spent.
- The diagnostic run (prints removed before committing) showed Murder on top of the ability, so
  Murder resolves first and kills Sphinx; the ability remains on the stack and is removed on the
  next resolution. That rules out stack ordering and an engine gap in `r608_2b_illegal_targets`.
  The real blocker was a pending 404.3 choice suspending priority: `arrange_graveyard` answers it
  and `pass_priority_all` then resolves the ability. No production code changed.
- Gates: `just check-crate verdigris-rule-engine`, `just fmt`, full `just t` (1577 passed,
  23 skipped; slowest 8.970 s). Report:
  `.local-run/orchestrator/2026-12-03-last-known-information/report-H6b.md`.

### Touched outside the home area
- `crates/rule-engine/__rules__/r602_2_activate_ability.rs` — owned by `verdigris-rule-engine`,
  leash-granted by the orchestrator for this job. No production code, vocabulary, parser, UI,
  legality path, `lele.toml`, `clippy.toml` or justfile change; the "lele.toml relaxes rules"
  banner is unchanged.
- `docs/branch-notes/verdigris-datalog.md` — this entry.

### Heads-up for other branches
- 608.2b already removes an activated ability whose chosen target left the zone; LastKnown (job A)
  does not make a moved target look legal. `any_target()` uses `creature()`, whose `permanent()`
  filter requires `OnBattlefield`, so the dead Sphinx fails the target filter.
- Any scenario where two cards reach the same graveyard at once opens a 404.3 `arrange_graveyard`
  choice that suspends priority until answered; tests must look up the buried cards and answer it
  before passing further.

## 2026-12-03 — Job: flatten vocabulary testing fixtures

### Agreed with the user
- Keep `vocabulary`'s test cards under `src/testing/cards/` instead of `src/testing/__fixtures__/cards/`, with the `ReferenceCard` type at `src/testing/reference_card.rs`; drop both intermediate `mod.rs` hops. This crate does not enable LELETEST006/`testing_layout`, so no dunder layout is required here.
- Drop the `test_usage` exemption for card fixtures: each card file opts out with `// no test_usage necessary`, and `all_cards.rs`'s registry test is named `test_usage` rather than adding a duplicate test.
- Keep the `[[glob_import]]` allowance (it also serves 21 keyword and 10 definition files), repointed to the new folder. The user first asked to remove it, then chose to keep it after seeing it covers 100 files.

### Changed
- `refactor(vocabulary): flatten testing fixtures into a cards directory` (this commit): 70 files moved from `src/testing/__fixtures__/cards/` to `src/testing/cards/`, `reference_card.rs` moved from `src/testing/__app__/`, the `__app__/` and `__fixtures__/` `mod.rs` files deleted, and `src/testing/mod.rs` rewritten as two module declarations plus the same flat re-export list. 68 card files gained the opt-out line; the `all_cards.rs` registry test was renamed to `test_usage`. In `crates/vocabulary/lele.toml` the `glob_import` folder was repointed and the `test_usage` exemption removed. Public `vocabulary::testing::*` API unchanged.
- Gates: `just fmt`, `just clippy`, `just lint`, full `just test` (1577 passed, 23 skipped; slowest 8.840 s).

### Touched outside the home area
- `crates/vocabulary/src/testing/**` — shared bottom layer, outside this branch's legality home area; all moves, the rewritten `mod.rs`, 68 opt-out lines and the renamed registry test. Downstream crates use the flat `vocabulary::testing::` path, so no downstream source changed.
- `crates/vocabulary/lele.toml` — user-requested config change, carried in the commit's `Lele-Config-Request` trailer. The "lele.toml relaxes rules" banner for `vocabulary` no longer lists the `test_usage` exemption for `src/testing/__fixtures__/cards`; `rule-engine`'s own exemption is untouched.
- `docs/branch-notes/verdigris-datalog.md` — this entry.

### Heads-up for other branches
- New vocabulary reference cards go to `crates/vocabulary/src/testing/cards/`, with entries in that folder's `mod.rs` and in `src/testing/mod.rs`; `REFERENCE_CARDS` stays in `cards/all_cards.rs`. `rule-engine`'s own `src/testing/__fixtures__/cards/` layout is unchanged.
- Vocabulary card files now end with `// no test_usage necessary` instead of relying on a crate-level exemption; `all_cards.rs`'s registry test is named `test_usage`.

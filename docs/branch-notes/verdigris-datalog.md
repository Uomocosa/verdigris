# verdigris-datalog

## 2026-12-16
### Agreed with the user
- P11-J1: Llanowar Elves is Elf Druid (CR 205.3m); use Hateflayer for the two Activate disagreement rows.
### Changed
- test(rule-engine): activate rows on real ability; Llanowar Elves is Elf Druid (DRUID const/export; two rows unignored/renamed).
### Touched outside the home area
- crates/vocabulary/src/constants.rs, crates/vocabulary/src/lib.rs, crates/vocabulary/src/testing/cards/llanowar_elves.rs.
### Heads-up for other branches
- Llanowar Elves fixture now has subtypes ELF, DRUID.

### Changed
- fix(rules): YOU on Play/Cast/Activate attempt resolves to would-be controller (CR 109.5). `EventArgs::WOULD_BE_CONTROLLER` + derive `#[arg(would_be_controller)]` on play.player/cast.caster/activate.player; `resolve` falls back when SPELL_OR_ABILITY absent.
- test: un-ignored `in_zone_of_you_on_play`; flipped `known_gaps` ControlledBy/OwnedBy Play expectations (now true when holder matches YOU, per 109.5).
### Touched outside the home area
- crates/vocabulary (event_args + play/cast/activate), crates/event-derive, crates/rule-engine/mtds/rules/resolve.rs.

## 2026-12-16 (P11-J3)
### Changed
- Inspected `__legality_rules__/measure_legality_projection.rs` + legality paths for P11-J3; attempted instrumentation edits then reverted to original test (ignored). Report: `.local-run/orchestrator/2026-12-12-datalog-line/report-P11-J3.md`. No production code changes.

## 2026-12-16 (P11-J4)
### Changed
- perf(rule-engine): `legal_actions` projects legality facts once and passes them to `push_activate_actions` (avoids second projection per refresh).

## 2026-12-16 (P11-J5)
### Changed
- perf(rule-engine): skip `pair_facts_for` per (event,pair) when no consulted entity holds an Allow/Restrict rule change; compute `legality_change_holders` once per projection, log run/skipped at `verdigris::datalog::projection`.
- refactor(rule-engine): compute `holder_changes` for event target once in `pair_facts_for` (reuse for restrict-waiver and restrict-added loops).

## 2026-12-16 (P12-J1)
### Changed
- test(rule-engine): logged legal_actions early-return branches (state missing/no holder/game over); busy red assert shows suspended priority (holder=None) => default return (0.0us).
- Investigated, no prod fix: busy Bolt cast under Thalia with only {R} accepted, leaving blocking pending choice/suspended priority. Report `.local-run/orchestrator/2026-12-12-datalog-line/report-P12-J1.md`.
- Follow-up: set busy mana to {R,R} for Thalia+Bolt; cast still paused (blocking pending choice / suspended priority) so no real legal_actions median yet.
- Fix: answered 404.3 graveyard-order pending choice in busy measure; busy legal_actions now real (median ~22182us). Not a prod bug.

## 2026-12-16 (P12-J2)
### Changed
- perf(rule-engine): per-event legality holder sets (`LegalityHolders.for_event`) so `pair_facts`/declare-blocker skip `pair_facts_for` unless a consulted entity has an Allow/Restrict relevant to that event (superset of `holder_changes` reads). Busy L::legal_actions 22182us -> 13342us, busy macro full 11241us -> 2898us (release measure); fallback facts 0.

## 2026-12-16 (P12-J3)
### Changed
- refactor(rule-engine): moved `consulted_entities` from `DatalogLegality` to `rules::Rules` (rules owns consulted-entity logic); callers use `answers.consulted_entities`; removed DatalogLegality delegate/body.

## 2026-12-16 (P12-K1)
### Changed
- feat(rule-engine): datalog `cast_from` fact (from `CastFromZone`) + `compile_cost_change_entry` translates `CostPattern.from` (In/NotIn); removed `cost_change_zone_error`.
- Origin-gated cost changes now apply via Datalog (r601_2f no longer falls back to base cost); stale r601_2f comment left for follow-up (out of leash).

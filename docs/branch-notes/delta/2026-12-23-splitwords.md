## 2026-12-23 (splitwords: split second is its keyword's own definition)

- Plan "Batch 4" item 23. Split second (702.61a) is now two `Continuous` abilities on the keyword, not a restriction in `__rules__`: `all(PLAYER).cant::<events::Cast>(players_casting()).as_long_as(in_zone(STACK).of(THIS)).functions_in(STACK)` and the same for `events::Activate` with `activating_player()`. The ability functions on the stack (113.6b).
- Removed the old mechanism: `Condition::StackHasKeyword` and its translation/evaluator, `Rules::stack_has_split_second`, the Rust refusals in `__rules__/r601_2a_cast.rs` and `__rules__/r602_2_activate_ability.rs`, and restriction 7 of `__restrictions__/r601_2a_cast.rs`.
- Root cause of the first red (`a_spell_with_split_second_prevents_other_spells_being_cast`): the restriction's role was the spell, but `all(PLAYER)` compiles per player, so it landed on the wrong entity. Fixed in the vocabulary helpers, not with a split-second special case. The Cast helper is `players_casting()`; a `casting()` already exists in `card_text/permissions.rs` for flash and offering, so I did not reuse that name.
- Counts that encoded the old seven Cast restrictions are now six: `base_restrictions.rs`, `build_program.rs` (and its set), `registry_base.rs`, and the twelve `translated_cast_*` tests in `__restrictions__/r601_2a_cast.rs`.

## Touched outside the home area

- `crates/rule-engine/__restrictions__/r601_2a_cast.rs` and `crates/rule-engine/mtds/solver/*` belong to `verdigris-datalog`. Touched because the approved plan covers them: the Cast restriction and the translated-count tests.
- `crates/vocabulary` (shared, additive): `card_text/restrictions.rs` (`players_casting`, `activating_player`), `card_text/mod.rs` (re-export), `keywords/r702_61a_split_second.rs`. Removals in `logic/condition.rs`, `card_text/conditions.rs`, `datalog/constants.rs`, `mtds/condition/*`.

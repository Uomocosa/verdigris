## 2026-12-23 (splitsecond: split second listing and suspend 702.62c)

### Agreed with the user
- Both legality fixes are done in this branch, although `crates/rule-engine/CLAUDE.md` gives legality to `verdigris-datalog`: the user decided this for these two bugs only (batch 4 of the plan).
- The listing bug for activation (split second, non-mana abilities) was not reproduced: its test was green before any change, so no code changed for it.
- The requested `all(PLAYER).cant(cast(another_spell())).as_long_as(THIS.is_in(STACK))` form is not built. The same legality is a condition `stack_has_keyword(split_second::ID)` in the restriction.

### Changed
- Split second listing (702.61a): new `Condition::StackHasKeyword` (vocabulary), restriction in `__restrictions__/r601_2a_cast.rs` (`forbid(stack_has_keyword(ID))`, unwaivable), translation in `mtds/solver/translate_condition.rs` (`on_stack(S), has_keyword(S, kw)`), vocabulary copy in `mtds/condition/supported_stack_has_keyword.rs`, Rust evaluator `mtds/rules/eval_stack_has_keyword.rs`.
- `mtds/solver/entity_facts.rs`: keyword facts are emitted for objects on the stack too (they were only emitted for battlefield and last-known objects).
- Suspend 702.62c: `mtds/solver/suspend_legality.rs` checks the Cast restrictions that static abilities put on the card (`holder_changes` for `Cast`, evaluated with `Rules::eval`). The ignored test in `__rules__/r116_2f_suspend_special_action.rs` is lifted.
- Test expectations updated for the one new Cast restriction: `__restrictions__/r601_2a_cast.rs` (count 7, translation test), `mtds/rules/base_restrictions.rs`, `mtds/solver/build_program.rs`, `mtds/solver/registry_base.rs`.

### Touched outside the home area
- `crates/vocabulary` (shared, additive): `logic/condition.rs` (variant `StackHasKeyword`), `card_text/conditions.rs` (`stack_has_keyword`), `datalog/constants.rs` (`ON_STACK`, `STACK_OBJECT_VAR`), `keywords/r702_61a_split_second.rs` (`ID` made `pub`), `mtds/condition/*` (supported, unsupported, mod).
- `crates/rule-engine/src/testing/__queries__/sample.rs`: one sample arm for the new variant.

### Heads-up for other branches
- Any exhaustive match on `logic::Condition` needs the new `StackHasKeyword` arm.
- `HAS_KEYWORD` facts now exist for stack objects; conditions that read keywords of spells on the stack see them.

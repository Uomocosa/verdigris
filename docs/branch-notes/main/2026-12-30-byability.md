## 2026-12-30 (byability: an event says "by that ability")

### Agreed with the user

A new condition `by_ability(keyword: KeywordId)`: the event happened as a result of the
resolving ability of that keyword, of this source (702.110b, 702.72c). An event that a
keyword's own rule defines belongs in that keyword's file — blocked for now, see Heads-up.

### Changed

`by_ability(..)` is `Condition::CausedBy` of the keyword id: a resolving keyword ability
writes its keyword id as the `cause` of the events it makes (608.2), instead of the general
resolution cause, following the state-based/turn-based abilities' existing cause stamping.
The keyword id is stamped onto triggered/activated abilities at expansion
(`Keyword::abilities_with_instance`), copied onto the stack object beside `pair`, and read at
resolution in `r608_2`. `EXPLOITS_A_CREATURE` now uses `by_ability(EXPLOIT)` (keeping its
creature and controller meaning), and `CHAMPIONED` uses `by_ability(CHAMPION)` in place of
the pair-scoped `this_way()`, so a third permanent watching a champion exile triggers too.
New test `a_sacrifice_by_another_ability_of_the_same_creature_is_not_an_exploit` (TEST
fixture, because no exploit card has a second sacrifice ability) and the aura_swap cause
assert updated to the keyword id. The definitions themselves did not move (see Heads-up);
the stale `definitions/exploit.rs` pointer in the exploit keyword file now reads
`definitions/exploits_a_creature.rs`.

### Touched outside the home area

`TriggeredAbility` and `ActivatedAbility::Effect` gained a `keyword: Option<KeywordId>`
field and `AbilityOnStack` a `keyword` field — types other crates read. `cause` values of
events made by resolving keyword abilities changed from `608.2/resolve` to the keyword id;
`DURING_RESOLUTION` still holds for spells. The `verdigris-vocabulary` word table gained
`by_ability(..)`.

### Heads-up for other branches

Task 1 of the brief (move `EXPLOITS_A_CREATURE`, `MUTATES`, `ROLL_TO_VISIT`/`result()` and
`CHAMPIONED` into their keyword files) is blocked on VRDG015: it flags any
`Definition::new` outside `definitions/` (`crates/verdigris-lint/mtds/definition_named/rule_check.rs`),
so the move needs a lint change, which waits for the user's explicit go (AGENTS rule 10).
Recorded in `docs/refactors/keyword-definitions-beside-keywords.md`; the
`verdigris-style` sentence on where a definition lives goes with that job.

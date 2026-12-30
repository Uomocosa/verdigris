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

## 2026-12-30 round 2 (byability: Mistbind Clique says "with this creature")

### Agreed with the user

Round 2 brief (`round2-byability.md`): the keyword id as `cause` stays; the Mistbind
Clique regression goes. Oracle text: "When a Faerie is championed with this creature,
tap all lands target player controls." `CHAMPIONED` (702.72c) stays general.

### Changed

Mistbind Clique's trigger is now `CHAMPIONED & this_way()`
(`crates/vocabulary/src/testing/cards/mistbind_clique.rs`), so only the Clique whose own
champion ability exiled the Faerie triggers. New red-first test
`mistbind_clique_only_the_championing_clique_triggers_for_its_own_champion_exile` in
`crates/rule-engine/tests/keywords/champion.rs`: a Clique already on the battlefield,
a second Clique is cast and champions a Faerie; exactly one "tap lands" trigger may
announce a target. Red before the fix: `left: 2, right: 1` at `champion.rs:388`
(both Cliques triggered). The other `CHAMPIONED` use, the invented
`TEST_CHAMPIONED_FAERIE_WATCHER` fixture, does not rely on pair scope (its test checks
its own champion exile and a Journey to Nowhere negative only) and is unchanged;
`CHAMPIONED`'s registry entry in `constants.rs` is unchanged too.

### Touched outside the home area

None beyond the two files above. No type changed shape.

### Heads-up for other branches

Task 3 check (no code change): every production reader of `RESOLUTION_CAUSE` /
`DURING_RESOLUTION` concerns a resolving spell, whose stack-to-graveyard move is still
written with `RESOLUTION_CAUSE` unconditionally by 608.2n
(`r608_2n_graveyard.rs:93`); buyback, rebound and haunt read that move, r603.6 queues
its zone-change triggers, and r608.3e writes the same cause for a permanent spell that
cannot enter. Keyword abilities are despawned by 608.2n, not moved, and no keyword
ability in the vocabulary puts a spell into a graveyard, so no keyword-caused event
reaches those readers with a different cause. The one test asserting a
`Did<Sacrifice>` cause of `608.2/resolve` is for a non-keyword spell (Diabolic Edict)
and is unaffected. Detail in the round-2 report.

## 2026-12-30 round 3 (byability: the four events move beside their keyword)

### Agreed with the user

Round 3 brief (`round3-byability.md`): no linter change now; an exclusion in
`crates/vocabulary/lele.toml` for `definition_named` (VRDG015) on `src/keywords`, and
the placement rule goes into `verdigris-style` §10. Task 1 of the original brief
(unblocked by the exemption) is done here.

### Changed

`EXPLOITS_A_CREATURE`, `MUTATES`, `ROLL_TO_VISIT` with `result()` and `CHAMPIONED`
moved from `src/definitions/` into their keyword files, below the keyword fn, each
with its quote (once per file — 702.159a and 702.72c keep their single quote on the
keyword fn, whose doc VRDG003 checks), `# Notes`, `DefinitionId` text and private
`default()`. The keyword macro writes its own `ID`, so the definition id consts are
named `EXPLOITS_A_CREATURE_ID`, `MUTATES_ID`, `ROLL_TO_VISIT_ID` and `CHAMPIONED_ID`;
`definitions/mod.rs` re-exports the four names from `keywords/`, and `keywords/mod.rs`
re-exports them by name, so cards keep the bare names and no id text changed.
`ROLL_TO_VISIT`'s old `test_usage` (in the deleted definition file) does not move:
keyword files hold no tests (`src/keywords` is a `no_tests` folder). `verdigris-style`
§10 gained the placement sentence (the linter doesn't check it, the reviewer does) and
the universal "in `definitions/`" sentences in `verdigris-vocabulary`, the style
RATIONALE/SMELLS and CHANGEABLE_RULES were corrected to match. The refactor note
`keyword-definitions-beside-keywords.md` is deleted; `vrdg015-checks-keyword-file-definitions.md`
records making VRDG015 check keyword-file definitions so the exemption can go.

### Touched outside the home area

`crates/vocabulary/lele.toml`: the one exemption above, at the user's request (see the
commit trailer). No behaviour or card change.

### Heads-up for other branches

Anything reading the four definition files by path should point at the keyword files
now (`r702_110a_exploit.rs`, `r702_140a_mutate.rs`, `r702_159a_visit.rs`,
`r702_72a_r702_72b_r702_72c_champion.rs`); the names and ids are unchanged.

## 2026-12-30 (groupverbs: verbs take a group)

### Agreed with the user

`all(X)` and `each(X)` are exact synonyms in a verb; a card uses its printed word
(`destroy(all(creature()))`, `exile(each(land()))`, 608.2f). The special-case words
`destroy_all`, `phase_out_all`, `phase_in_all`, `each_opponent()`, `each(X).tap()` and
`each(X).exile()` are gone.

### Changed

- `EffectSubject::Group(logic::Each)` (`crates/vocabulary/src/logic/effect_subject.rs`):
  built from `all(X)` and `each(X)`; every verb taking an `EffectSubject` accepts a group,
  as do `exile(..)` (via `terms::Exiled`) and `tap(..)` (via the new `terms::TapSubject`).
  A group of objects becomes `EffectKind::Each`, so one object at a time gets the verb;
  a group of players given to an object verb logs a warning in the performer.
- Removed `EffectKind::DestroyAll`, `PhaseOutAll`, `PhaseInAll` and their builders and
  performer arms; cleave and overload already edit the filter inside `EffectKind::Each`.
- Cards rewritten with their printed word: Sublime Exhalation, Path of Peril, Realm Razer,
  Mistbind Clique, Kjeldoran Frostbeast, Time and Tide, Teferi's Protection, Platinum Angel.

### Touched outside the home area

- `crates/vocabulary` (`logic`, `terms`, `card_text`, testing cards) and `crates/rule-engine`
  (`mtds/effect_performer`, prelude/effects/statics re-exports, testing cards, one keyword test).
- `.opencode/skills/verdigris-vocabulary/SKILL.md` (the `each_opponent()` row).
- Public API other crates read: `tap(..)` now takes `impl Into<terms::TapSubject>`
  (`Selection` and `THIS` still work); `destroy_all`/`phase_in_all`/`phase_out_all`/
  `each_opponent` and the three `EffectKind` variants no longer exist.

### Heads-up for other branches

- A group verb acts only on battlefield objects (`EffectKind::Each` stops there), so
  `counter(all(spell()))` or a graveyard group finds nothing; not a printed wording today.
- `reveal(all(..))` does nothing by construction (no single revealed object).
- Job 2 (`onegroup`) still owes one type for `all`/`each`; the report lists both method sets.

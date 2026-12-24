## 2026-12-24 (sacrifice: one `sacrifice(what)` for every sacrifice effect)

### Agreed with the user
- K19: `sacrifice(THIS)`, `sacrifice(created.tokens())`, `YOU.sacrifice(one(creature()))`, `DEFENDING_PLAYER.sacrifice(n * permanent())`.
- Costs keep `sacrifice_this()`; `AdditionalCost::sacrifice` is not part of this job.

### Changed
- Refactor, no test added. `terms::Sacrificed` (new `terms/sacrificed.rs`): `These(EffectSubject)` or `Chosen(Selection)`; `From<Sacrificed> for logic::Effect` maps `These(Object(Created))` to `SacrificeObjects`, other `These` to `SacrificeObject`, `Chosen` to `EffectKind::Sacrifice`.
- `terms::Selection` (new `terms/selection.rs`): a count of objects matching a filter, general to any choosing verb. `Mul<Filter>` for `KeywordAmount`, `u32`, `Amount`.
- `card_text::one(filter)` (new `card_text/one.rs`): `Selection` with count 1.
- `card_text::sacrifice(what: impl Into<Sacrificed>)` replaces the count form; `sacrifice_object` and `sacrifice_objects` removed. `Target`, `You` and `ArgRef` `sacrifice` take `impl Into<Sacrificed>`.
- Call sites updated: echo, champion, fading, cumulative upkeep, blitz, evoke, vanishing, decayed, encore, mobilize, exploit, annihilator, diabolic edict, `logic/effect.rs` test, `logic/target.rs` test.
- `.opencode/skills/verdigris-style/references/SMELLS.md` and `verdigris-vocabulary/SKILL.md` examples updated.

### Touched outside the home area
- `crates/vocabulary` (shared, per its CLAUDE.md): public API change: `card_text::sacrifice_object`, `card_text::sacrifice_objects` removed; `card_text::sacrifice` and the `sacrifice` verbs take a `Sacrificed` now.
- `.opencode/skills/verdigris-style/references/SMELLS.md`, `.opencode/skills/verdigris-vocabulary/SKILL.md`.

### Heads-up for other branches
- Use `sacrifice(THIS)` and `sacrifice(one(filter))`. `sacrifice_object` / `sacrifice_objects` / the count form no longer exist.
- `any_number_of(..)` is not supported yet: the plan defers it to batch 9 (devour).

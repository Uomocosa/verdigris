## 2026-12-29 (c6-performer: the effect performer says each step once)

### Agreed with the user
- Epic c6 plan (user approved 2026-12-28): milestone 1 refactor jobs change no behaviour, compile only; a job that does a `docs/refactors/` entry deletes its file.

### Changed
- Eight refactor entries done, files deleted: `apply-modification-player-case`, `bind-then-source-helper-enums`, `search-outputs-repeats-spell-of`, `resolve-player-else-for-each-round-written-twice`, `argref-created-alias-variants`, `carries-then-written-twice`, `created-tokens-entering-written-twice`, `keyword-amount-in-resolve-amount-and-monstrosity`.
- `ApplyModification` for players moved from `perform.rs` into `perform_continuous_effects` (checked first, so it still wins over the object case; raw `effect.duration` kept).
- `bind_then_source`: helper `Target`/`Bound` enums and unreachable fallbacks gone; the condition half is its own delegate `EffectPerformer::bind_then_condition` (mirrors `bind_each_condition`).
- `search_outputs` calls `performer.spell_of(context)`; `BecomeAttacking` calls `performer.attacking_player`.
- `ArgRef::ExiledNotCast`, `RevealedChosen`, `RevealedNotCast` deleted; `ExiledFromTop::not_cast()` and `Revealed::chosen()/not_cast()` return `Created`. Every reader now matches `Created` once (this also gives `named_subject` the revealed cards, which it missed).
- One `EffectOutput::carries_then` (all seven event kinds with a `then`) used by `perform_and_write` and r608.2c's `write_outputs`; r608's three-kind copy deleted.
- One `MoveAnnouncer::enter_created_token` (returns `zones::CreatedTokenEntering`) used by r701.7a and r608.2c's `enter_created_tokens`; r701.7a still writes its `Did<Create>` for `Entered` and `AlreadyInZone`.
- `monstrosity(n)` writes `n * PLUS_ONE_PLUS_ONE`; the `resolve_amount` test writes `2 * Amount::Fixed(3)`.

### Touched outside the home area
- Types other crates read: `vocabulary::terms::ArgRef` lost three variants; new `zones::CreatedTokenEntering`; `MoveAnnouncer` gained an `enters_tapped` query field and a method; `EffectPerformer` gained `bind_then_condition` and `perform_continuous_effects` gained an `affected` parameter.
- Doc prose naming the deleted variants updated in r701_13a and r701_20a `# Notes`; readers updated in `vocabulary` (`card_text/arg_refs.rs`, `card_text/effects/cast_without_paying.rs`, `logic/cost_or_effect.rs` test), `mtds/rules/` (`affected_player.rs`, `resolve.rs`) and r614.1a's reader.

### Heads-up for other branches
- `ArgRef::Created` is now also the follow-up's picked/not-cast revealed and exiled cards; `cast_without_paying(Created)` now builds `CastObjects(Created)` (ripple's path), which also moves rebound's delayed cast from `CastWithoutPaying` onto it — see the job report. `EffectOutput::carries_then` is the one list of events that carry a follow-up.

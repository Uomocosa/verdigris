# `ExiledNotCast`, `RevealedChosen` and `RevealedNotCast` all resolve exactly like `Created`

Seen: 2026-12-25, advisor report 2 (Refactor 2)
Where: crates/vocabulary/src/terms/arg_ref.rs:29 (`Created`), :44 (`ExiledNotCast`), :47 (`RevealedChosen`), :51 (`RevealedNotCast`); resolved as `context.created` at crates/rule-engine/mtds/effect_performer/resolve_effect_inputs.rs:31-34 and referenced_objects.rs:22-27
Why: the three new variants mean the same as `Created` ("the objects the follow-up is applied with"), so every match on `ArgRef` lists them again (about seven places each: resolve, referenced objects, affected player, entering object, …). The copies have already drifted: `named_subject` handles `ExiledNotCast` (named_subject.rs:30) but not the two `Revealed*` variants, which fall through to `None` there.

Before: `terms::ArgRef::ExiledNotCast | terms::ArgRef::RevealedChosen | terms::ArgRef::RevealedNotCast => context.created.clone()` repeated per reader.
After: the three names are `Created` (constructors on `ExiledFromTop`/`Revealed` return it), so each reader matches `Created` once.

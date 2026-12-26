# Ten identical `IntoModifications` impls

Seen: 2026-12-27, b10fix job (brief item 5)
Where: crates/vocabulary/src/terms/modification.rs:51-137
Why: ten types — `logic::Effect`, `logic::CostOrEffect`, `logic::Additional`, `logic::RatherThan`, `logic::MayCastFrom`, `terms::TriggeredAbility`, `terms::ActivatedAbility`, `terms::Continuous`, `terms::Replacement`, `terms::OptionalEntering` — each get the same hand-written impl `fn into_modifications(self) -> Vec<Modification> { vec![Modification::from(self)] }`. A change to that shape (logging, stamping) must be made ten times; a new ability type needs an eleventh copy written by hand.

Before: ten by-hand `impl IntoModifications for X { vec![Modification::from(self)] }` blocks.
After: a macro or a blanket helper generating them, e.g. `impl_into_modifications!(logic::Effect, logic::Additional, ..)` expanding to the same impls, so the shape lives in one place.

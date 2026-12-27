# `then` closures need `.into()` since `put(..).into(..)` is a cost or an effect

Seen: 2026-12-27, m2cost (C7: `put(..).into(HAND.of(OWNER))` started returning `logic::CostOrEffect`, so effect-only positions take `.into()`)
Where: `crates/vocabulary/src/card_text/effects/choose.rs:20`, `search.rs:48`, `create.rs:42`, `create_copy_of.rs:86`, `look_at_top.rs:10`, `reveal_top.rs:19`, `exile_from_top_of.rs:32` (each `then` takes `impl FnOnce(..) -> logic::Effect`); users that now end in `.into()`, e.g. `crates/vocabulary/src/keywords/r702_124i_partner_with.rs:26`, `r702_29a_r702_29e_r702_29f_cycling.rs:45`, `r702_53a_transmute.rs:25`, `r702_71a_transfigure.rs:16`
Why: `put(..).into(..)` is the one verb that is a cost or an effect by position (m2cost), so it returns the combined type. Every `then` closure that returns a put therefore appends `.into()` to convert back to a plain `Effect` — noise at every call site, and easy to forget (a missing `.into()` is a type error, an extra one reads as if the put were optional). The same shape is written in seven `then` signatures.

Before: `pub fn then(self, follow_up: impl FnOnce(logic::Found) -> logic::Effect) -> logic::Effect`, and callers write `.then(|found| put(found).into(HAND.of(YOU)).into())`.
After: `pub fn then(self, follow_up: impl FnOnce(logic::Found) -> impl Into<logic::Effect>) -> logic::Effect` on each `then` (converting inside), and callers write `.then(|found| put(found).into(HAND.of(YOU)))`. Behaviour-preserving: `CostOrEffect` converts to the same `Effect` it already built.

# Builders that silently do nothing instead of not compiling

Seen: 2026-12-28, kr6 fix3 job (advisor3 Refactor 1)
Where: `crates/vocabulary/src/terms/sacrificed.rs:58`; `crates/vocabulary/src/terms/player_quantity_of.rs:30`; `crates/vocabulary/src/card_text/as_enters.rs:28`
Why: three builders accept a form they cannot mean, silently: `sacrifice(any_number_of(..))` used as an ordinary effect is `EffectKind::Nothing` (the `Entering` arm exists for devour's entering choice, 702.82a/c); an amount read from `life().of(YOU)` is `Fixed(0)` (only counters on one object have an amount form); `as_enters(draw(1))` goes through the `CostOrEffect` impl and becomes a reveal-any-cards entering choice, while `as_enters(delayed(..))` goes through the `Effect` impl and works as a follow-up. A definition written in one of these forms compiles and does the wrong thing, and the reader has to check each site by hand.

Before: `sacrifice(any_number_of(..))` as an effect, `life().of(YOU)` or another non-counters player quantity in an amount slot, and `as_enters(draw(1))` all compile to a no-op or a different choice.
After: narrower types that refuse these forms (an entering-only sacrifice and entering-only `as_enters` argument), or the unpayable-cost assert extended to these shapes so a definition using one fails its test.

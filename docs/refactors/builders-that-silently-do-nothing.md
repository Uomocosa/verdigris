# Builders that silently do nothing instead of not compiling

Seen: 2026-12-28, kr6 fix3 job (advisor3 Refactor 1)
Seen: 2026-12-29, c6 shapes job — the `sacrifice(any_number_of(..))` and `as_enters(draw(1))` forms now refuse to compile (`EnteringSacrifice`, and `as_enters` accepting `Delayed` instead of any `Effect`); they are removed below. The amount form remains: it would need a counters-only quantity type, a new public word, so it stays here.
Where: `crates/vocabulary/src/terms/player_quantity_of.rs:30`
Why: an amount read from `life().of(YOU)` is `Fixed(0)` (only counters on one object have an amount form). A definition written in this form compiles and does the wrong thing, and the reader has to check each site by hand.

Before: `life().of(YOU)` or another non-counters player quantity in an amount slot compiles to `Fixed(0)`.
After: narrower types that refuse this form (a counters-only quantity whose `of(..)` converts to an amount, while other quantities do not), or the unpayable-cost assert extended to this shape so a definition using it fails its test.

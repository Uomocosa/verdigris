# `bind_then_source` uses two helper enums and fallback arms that can't run

Seen: 2026-12-26, fix5 job
Where: crates/rule-engine/mtds/effect_performer/bind_then_source.rs:14 (`Target`/`Bound` enums at :14-:22, the fallback arms in `bound_kind`/`bound_condition` at :24-:34 and :83-:89)
Why: `Target::Kind` only ever returns `Bound::Kind` and `Target::Condition` only `Bound::Condition`, so the `Bound::Condition(_) => Nothing` and `Bound::Kind(_) => True` fallbacks can never run; a reader has to check every call to see that, and the condition half is tangled into the kind half through the enum pair.

Before: one `recursion` over `Target`/`Bound` with `bound_kind`/`bound_condition` closures unwrapping the wrong variant as `Nothing`/`True`.
After: the condition half is its own method (binding `Of`/`Is`/`All`/`Any`/`Not` recursively), called from the kind match; no helper enums, no unreachable fallback arms.

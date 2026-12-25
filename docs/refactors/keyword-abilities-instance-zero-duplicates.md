# Keyword::abilities() and additional_cost() rewrite their _with_instance(0) forms

Seen: 2026-12-25, advisor report 3 (Refactor 4), recorded by the m3fix job
Where: crates/vocabulary/mtds/keyword/abilities.rs (body identical to abilities_with_instance.rs with instance 0); crates/vocabulary/mtds/keyword/additional_cost.rs (same shape as additional_cost_with_instance.rs)
Why: `abilities()` stamps instance 0 by hand instead of calling `abilities_with_instance(0)`, and `additional_cost()` repeats the params-then-abilities search `additional_cost_with_instance` already does. A change to stamping or lookup must be made twice.

Before: `pub fn abilities(keyword) -> Vec<Modification> { … stamp_instance(keyword.id, 0) … }` written out again.
After: `abilities(keyword)` is `abilities_with_instance(keyword, 0)`; `additional_cost(keyword)` is `additional_cost_with_instance(keyword, 0)`.

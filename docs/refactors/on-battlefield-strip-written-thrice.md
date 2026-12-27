# Removing "on the battlefield" from a condition is written three times

Seen: 2026-12-27, m2zones (two copies in `logic/filter.rs`: `Filter::in_zone` and the then-existing `Filter::died`); m2within removed `died()` and the same strip reappeared in the engine and the solver, so there are three copies now
Where: `crates/vocabulary/src/logic/filter.rs:135` (`Filter::in_zone`); `crates/rule-engine/mtds/rules/delegated_pattern.rs:12` (the `provided(DIE)` rewrite); `crates/rule-engine/mtds/solver/died_subject_of.rs:16` (the same rewrite for the solver)
Why: each copy hand-writes the match on `Condition::All`, filters out `Has(OnBattlefield)` and rebuilds `True`/`All`. They have already drifted: only `Filter::in_zone` also turns a bare `Has(OnBattlefield)` condition into `True`, the other two leave it standing. A change to "what a stated zone or a died subject drops" must be made in three places, and the drift shows they are not kept in step.

Before: three copies of the strip match, one of them handling the bare condition and the other two not.
After: one `without_battlefield(condition)` helper on `logic::Condition` (dropping `Has(OnBattlefield)` from an `All`, and a bare `Has(OnBattlefield)` becoming `True`), called by `Filter::in_zone`, `delegated_pattern` and `died_subject_of`; the two `provided(DIE)` rewrites then also agree on a bare `permanent()` subject.

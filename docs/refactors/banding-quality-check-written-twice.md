# Banding "holder has the quality, and so do the others" written twice

Seen: 2026-12-28, kw8 advisor review 2 (`report-advisor2.md`, Refactor)
Where: `crates/rule-engine/mtds/declarations/validate_attackers_in_bands.rs:26` (plain banding) and `:30` (matches quality) with `:37` (quality band); `crates/rule-engine/__comprehensive_rules__/r510_1_r510_1a_r510_1b_r510_1c_r510_1d_r510_2_combat_damage.rs:92` (`has_plain_banding`), `:100` (`matches_quality`) and `:112` (`divides_for_band`)
Why: the same two helpers — a creature has plain banding, and a holder's written quality matches a candidate — are written once as closures and once as free functions, so a fix to how banding is read (702.22) has to be made in two places and can drift.

Before: `validate_attackers_in_bands` closes over `plain_banding`/`matches_quality`/`is_quality_band`, and `r510_1..combat_damage` re-implements them as `has_plain_banding`/`matches_quality`/`divides_for_band`.
After: one pair of methods on `Rules` (plain-banding check and holder-quality-matches-candidate check) serving both callers; each caller keeps only its own group logic.

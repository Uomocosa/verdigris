# "Without paying its mana cost" has two spellings, `cost: None` and `Some({0})`

Seen: 2026-12-29, c6 advisor milestone 1 review (`report-advisor1.md`, Refactor 3)
Where: `crates/rule-engine/mtds/effect_performer/perform_permanent_effects.rs:25,165` (`cost: None`), `crates/rule-engine/mtds/effect_performer/cast_objects.rs:31` (`Some(ActionCost::mana_only(..))`), `crates/vocabulary/src/events/cast_during_resolution.rs` (the doc still says `None` is the one)
Why: one meaning, two spellings; the `None` fallback also labels cascade's and suspend's casts `702.88a/rebound` (`crates/rule-engine/__comprehensive_rules__/r702_88a_rebound.rs`). Use one form.

Before: `cost: None` here, `cost: Some(ActionCost::mana_only(id, Mana::default(), from))` there
After: a single spelling for a cast without paying its mana cost, and its doc.

use derive_more::Deref;

/// The N of a keyword ability such as bushido N.
///
/// # Notes
///
/// Signed on purpose. 702.1b: “An effect that grants an object a keyword ability may define a
/// variable in that ability based on characteristics of that object or other information about the
/// game state. For these abilities, the value of that variable is constantly reevaluated.”
/// 107.1b: “However, it’s possible for a game value, such as a creature’s power, to be less than
/// zero. If a calculation or comparison needs to use a negative value, it does so.” A granted
/// “bushido X, where X is its power” can have a negative X: no rule makes N non-negative.
///
/// 107.1b clamps the result of an effect, not N: “If a calculation that would determine the result
/// of an effect yields a negative number, zero is used instead …”. The clamp happens when an
/// amount becomes an effect result — `From<KeywordAmount> for Amount`
/// (`plugins/magic/vocabulary/src/terms/amount.rs:37-41`) and `Amount::Times`
/// (`crates/rule-engine/mtds/effect_performer/resolve_amount.rs:76-77`) — not when N is built.
///
/// Limitation: N is fixed when the keyword is built. 702.1b’s “constantly reevaluated” variable
/// needs `KeywordAmount` to hold an `Amount` instead of an `i32`; no card needs it yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref, serde::Serialize, serde::Deserialize)]
pub struct KeywordAmount(pub i32);

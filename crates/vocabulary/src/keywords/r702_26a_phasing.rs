use crate::prelude::*;

/// 702.26a
///
/// Phasing is a static ability that modifies the rules of the untap step. During each player’s
/// untap step, before the active player untaps permanents, all phased-in permanents with phasing
/// that player controls “phase out.” Simultaneously, all phased-out permanents that had phased out
/// under that player’s control “phase in.”
///
/// # Notes
///
/// The ability itself is a marker: the untap-step action that reads it is 502.1 in
/// `rule-engine/__rules__/r502_1_phasing.rs`. 702.26b-p are the rules of that action, not
/// additional abilities of the keyword.
#[must_use]
pub fn phasing() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities).redundant()
}

const ID: terms::KeywordId = terms::KeywordId("702.26/phasing");

const fn abilities() -> Vec<terms::Modification> {
    Vec::new()
}

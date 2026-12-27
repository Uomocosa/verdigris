use crate::prelude::*;

/// 702.20a
///
/// Vigilance is a static ability that modifies the rules for the declare attackers step.
#[keyword("702.20/vigilance", redundant)]
pub fn vigilance() -> logic::Keyword {
    THIS.doesnt(TAP).when_caused_by(attack())
}

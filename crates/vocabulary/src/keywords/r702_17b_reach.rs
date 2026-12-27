use crate::keywords;
use crate::prelude::*;

/// 702.17b
///
/// A creature with flying can’t be blocked except by creatures with flying and/or reach. (See rule
/// 509, “Declare Blockers Step,” and rule 702.9, “Flying.”)
///
/// # Reminder text
///
/// "This creature can block creatures with flying."
#[keyword("702.17/reach", redundant)]
pub fn reach() -> logic::Keyword {
    THIS.ignores(keywords::flying::BLOCKERS).when(&block())
}

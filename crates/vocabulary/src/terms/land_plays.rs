use crate::logic;
use crate::logic::value_rule::ValueRule;
use crate::terms;

/// 305.2.
///
/// A player can normally play one land during their turn; however, continuous effects may increase
/// this number.
pub struct LandPlays;

#[rustfmt::skip]
impl ValueRule for LandPlays {
    const ID: terms::RuleId = terms::RuleId("305.2/land-plays");
    fn default() -> logic::Limit { logic::Limit::At(1) }
}

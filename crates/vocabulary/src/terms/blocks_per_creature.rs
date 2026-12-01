use crate::logic;
use crate::logic::value_rule::ValueRule;
use crate::terms;

pub struct BlocksPerCreature;

#[rustfmt::skip]
impl ValueRule for BlocksPerCreature {
    const ID: terms::RuleId = terms::RuleId("509.1a/blocks-per-creature");
    fn default() -> logic::Limit { logic::Limit::At(1) }
}

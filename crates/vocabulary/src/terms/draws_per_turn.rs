use crate::logic;
use crate::logic::value_rule::ValueRule;
use crate::terms;

pub struct DrawsPerTurn;

#[rustfmt::skip]
impl ValueRule for DrawsPerTurn {
    const ID: terms::RuleId = terms::RuleId("121.2b/draws-per-turn");
    fn default() -> logic::Limit { logic::Limit::NoMaximum }
}

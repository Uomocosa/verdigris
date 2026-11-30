use crate::rules;
use crate::rules::traits::value_rule::ValueRule;

pub struct DrawsPerTurn;

#[rustfmt::skip]
impl ValueRule for DrawsPerTurn {
    const ID: rules::RuleId = rules::RuleId("121.2b/draws-per-turn");
    fn default() -> rules::Limit { rules::Limit::NoMaximum }
}

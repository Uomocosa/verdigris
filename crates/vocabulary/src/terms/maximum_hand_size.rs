use crate::logic;
use crate::logic::value_rule::ValueRule;
use crate::terms;

pub struct MaximumHandSize;

#[rustfmt::skip]
impl ValueRule for MaximumHandSize {
    const ID: terms::RuleId = terms::RuleId("402.2/maximum-hand-size");
    fn default() -> logic::Limit { logic::Limit::At(7) }
}

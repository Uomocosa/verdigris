use vocabulary::terms;

use crate::rules;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paid {
    Alternative(terms::KeywordId),
    Additional(terms::KeywordId),
}

impl Paid {
    #[must_use]
    pub fn of(condition: &rules::Condition) -> Option<Self> {
        match condition {
            rules::Condition::Of(_, inner) => Self::of(inner),
            rules::Condition::PaidAlternativeCost(id) => Some(Self::Alternative(*id)),
            rules::Condition::PaidAdditionalCost(id) => Some(Self::Additional(*id)),
            _ => None,
        }
    }
}

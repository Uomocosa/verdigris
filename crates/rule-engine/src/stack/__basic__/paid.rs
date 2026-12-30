use magic_vocabulary::terms;

use crate::rules;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paid {
    Alternative(terms::KeywordId, u32),
    Additional(terms::KeywordId, u32),
}

impl Paid {
    #[must_use]
    pub fn of(condition: &rules::Condition) -> Option<Self> {
        match condition {
            rules::Condition::Of(_, inner) => Self::of(inner),
            rules::Condition::PaidAlternativeCost(id, instance) => {
                Some(Self::Alternative(*id, *instance))
            }
            rules::Condition::PaidAdditionalCost(id, instance) => {
                Some(Self::Additional(*id, *instance))
            }
            _ => None,
        }
    }
}

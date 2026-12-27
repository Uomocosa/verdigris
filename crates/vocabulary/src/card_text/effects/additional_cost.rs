use crate::logic;
use crate::terms;

#[must_use]
pub fn additional_cost(id: terms::KeywordId) -> logic::Additional {
    logic::Additional {
        id,
        pay: logic::Cost::default(),
        from: None,
        when: terms::AdditionalCostWhen::Announced,
        repeatable: false,
    }
}

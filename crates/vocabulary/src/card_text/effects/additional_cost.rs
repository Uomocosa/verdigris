use crate::logic;
use crate::terms;

#[must_use]
pub fn additional_cost(id: terms::KeywordId) -> logic::Additional {
    logic::Additional {
        id,
        mana: logic::Cost::default(),
        parts: Vec::new(),
        from: None,
        when: terms::AdditionalCostWhen::Announced,
        repeatable: false,
    }
}

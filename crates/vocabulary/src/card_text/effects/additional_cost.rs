use crate::card_text;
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

#[must_use]
pub fn additional_cost_of_chosen_modes(id: terms::KeywordId) -> logic::Additional {
    additional_cost(id).may(card_text::costs_of_chosen_modes()).for_chosen_modes()
}

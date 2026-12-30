use std::collections::HashMap;

use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Entity;

use crate::events;
use crate::rules;

#[derive(Debug, Clone, Copy)]
pub struct Evaluator;

#[atomic_delegates]
impl Evaluator {
    #[must_use]
    pub fn illegal_reasons<E: magic_vocabulary::logic::event::Event>(
        rules: &rules::Rules,
        event: &E,
        proposal: Option<&HashMap<Entity, u32>>,
    ) -> Vec<rules::Why> {
    }
    pub fn illegal_reasons_in_form(
        rules: &rules::Rules,
        event: &events::Cast,
        form: magic_vocabulary::terms::CastForm,
    ) -> Vec<rules::Why> {
    }
}

#[rustfmt::skip]
impl Evaluator {
    #[must_use]
    pub fn legal<E: magic_vocabulary::logic::event::Event>(rules: &rules::Rules, event: &E) -> bool {
        Self::illegal_reasons(rules, event, None).is_empty()
    }

    #[must_use]
    pub fn legal_in_form(
        rules: &rules::Rules,
        event: &events::Cast,
        form: magic_vocabulary::terms::CastForm,
    ) -> bool {
        Self::illegal_reasons_in_form(rules, event, form).is_empty()
    }

    #[must_use]
    pub fn legal_with_proposal<E: magic_vocabulary::logic::event::Event>(
        rules: &rules::Rules,
        event: &E,
        proposal: &HashMap<Entity, u32>,
    ) -> bool {
        Self::illegal_reasons(rules, event, Some(proposal)).is_empty()
    }
}

// no test_usage necessary

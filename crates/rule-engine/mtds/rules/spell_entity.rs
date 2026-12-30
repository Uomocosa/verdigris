use bevy::prelude::Entity;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::logic::event_args::EventArgs;

use crate::events;
use crate::rules;

pub fn spell_entity<E: Event>(_answers: &rules::Rules, event: &E) -> Option<Entity> {
    event.arg(events::AbilityContext::SPELL_OR_ABILITY).and_then(|value| value.entity()).or_else(
        || {
            (E::args() == events::Cast::args())
                .then(|| event.arg(events::Cast::SPELL).and_then(|value| value.entity()))
                .flatten()
        },
    )
}

// no test_usage necessary

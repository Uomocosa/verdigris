use bevy::prelude::Entity;
use magic_vocabulary::logic::{ArgValue, EventById};
use magic_vocabulary::terms::PlayerId;

use crate::plugins;
use crate::plugins::bevy_systems::issue_handle::issue_handle;

pub fn handed_events(events: &[EventById], state: &mut plugins::GameRuleState) -> Vec<EventById> {
    let handle = |state: &mut plugins::GameRuleState, entity: Entity| {
        Entity::from_bits(u64::from(issue_handle(state, entity)))
    };
    events
        .iter()
        .map(|event| EventById {
            id: event.id,
            args: event
                .args
                .iter()
                .map(|(id, value)| {
                    let value = match value {
                        ArgValue::Player(player) => {
                            ArgValue::Player(PlayerId(handle(state, **player)))
                        }
                        ArgValue::Entity(entity) => ArgValue::Entity(handle(state, *entity)),
                        ArgValue::Entities(entities) => ArgValue::Entities(
                            entities.iter().map(|entity| handle(state, *entity)).collect(),
                        ),
                        other => other.clone(),
                    };
                    (*id, value)
                })
                .collect(),
        })
        .collect()
}

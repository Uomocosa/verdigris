use bevy::prelude::{Entity, EntityRef};
use magic_vocabulary::terms;

use crate::rules;

pub fn targets(id: terms::ComponentId, entity: &EntityRef<'_>) -> Option<Vec<Entity>> {
    rules::ComponentTable::lookup(id).map_or_else(
        || {
            bevy::log::error!(
                target: "verdigris::component_table",
                component = %*id,
                "no component table entry for this ComponentId"
            );
            None
        },
        |entry| entry.targets.and_then(|targets| targets(entity)),
    )
}

// no test_usage necessary

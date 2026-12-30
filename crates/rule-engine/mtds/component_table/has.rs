use bevy::prelude::EntityRef;
use magic_vocabulary::terms;

use crate::rules;

pub fn has(id: terms::ComponentId, entity: &EntityRef<'_>) -> bool {
    rules::ComponentTable::lookup(id).map_or_else(
        || {
            bevy::log::error!(
                target: "verdigris::component_table",
                component = %*id,
                "no component table entry for this ComponentId"
            );
            false
        },
        |entry| (entry.has)(entity),
    )
}

// no test_usage necessary

use bevy::prelude::Entity;

use crate::plugins;

pub fn issue_handle(state: &mut plugins::GameRuleState, entity: Entity) -> u32 {
    let (by_entity, by_handle, next_handle, _asked) = state;
    if let Some(handle) = by_entity.get(&entity) {
        return *handle;
    }
    let handle = *next_handle;
    *next_handle = next_handle.saturating_add(1).max(1);
    by_entity.insert(entity, handle);
    by_handle.insert(handle, entity);
    handle
}

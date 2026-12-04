use bevy::prelude::{Added, Commands, Entity, Query, ResMut, Without};

use crate::zones;

type MovedObjects<'w, 's> = Query<
    'w,
    's,
    (Entity, &'static zones::LeftZone),
    (Added<zones::LeftZone>, Without<zones::LastKnown>),
>;

pub fn freeze_last_known_after_state_based_actions(
    mut commands: Commands,
    moved: MovedObjects<'_, '_>,
    mut before_sba: ResMut<zones::LastKnownBeforeStateBasedActions>,
) {
    for (old, _) in &moved {
        if let Some(last_known) = before_sba.get(&old) {
            commands.entity(old).insert(last_known.clone());
        }
    }
    before_sba.clear();
}

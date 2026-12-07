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
            bevy::log::trace!(
                target: "verdigris::603.10",
                old = ?old,
                on_battlefield = last_known.characteristics.on_battlefield,
                power_toughness = ?last_known.characteristics.power_toughness,
                "freeze last known after sba"
            );
            commands.entity(old).insert(last_known.clone());
        }
    }
    before_sba.clear();
}

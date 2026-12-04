use bevy::prelude::{Added, Commands, Entity, Query, Without};

use crate::counters;
use crate::rules;
use crate::zones;

type MovedObjects<'w, 's> = Query<
    'w,
    's,
    (Entity, &'static zones::LeftZone),
    (Added<zones::LeftZone>, Without<zones::LastKnown>),
>;

pub fn freeze_last_known(
    mut commands: Commands,
    moved: MovedObjects<'_, '_>,
    answers: rules::Rules,
) {
    for (old, _) in &moved {
        let counters = answers
            .entities
            .get(old)
            .ok()
            .and_then(|entity| entity.get::<counters::Counters>().map(|held| (*held).clone()))
            .unwrap_or_default();
        commands.entity(old).insert(zones::LastKnown {
            characteristics: answers.characteristics(old),
            counters,
        });
    }
}

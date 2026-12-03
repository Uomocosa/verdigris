use bevy::prelude::{Added, Commands, Entity, Query, Without};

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
        commands.entity(old).insert(zones::LastKnown(answers.characteristics(old)));
    }
}

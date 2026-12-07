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
        let last_known = zones::LastKnown {
            characteristics: answers.characteristics(old, false),
            counters,
        };
        bevy::log::trace!(
            target: "verdigris::603.10",
            old = ?old,
            on_battlefield = last_known.characteristics.on_battlefield,
            power_toughness = ?last_known.characteristics.power_toughness,
            "freeze last known"
        );
        commands.entity(old).insert(last_known);
    }
}

use bevy::prelude::{Entity, Query, ResMut, With};

use crate::cards;
use crate::counters;
use crate::rules;
use crate::zones;

type Permanents<'w, 's> =
    Query<'w, 's, (Entity, Option<&'static counters::Counters>), With<cards::OnBattlefield>>;

pub fn snapshot_last_known_before_state_based_actions(
    permanents: Permanents<'_, '_>,
    answers: rules::Rules,
    mut before_sba: ResMut<zones::LastKnownBeforeStateBasedActions>,
) {
    let mut count = 0usize;
    for (permanent, held) in &permanents {
        let last_known = zones::LastKnown {
            characteristics: answers.characteristics(permanent, false),
            counters: held.map_or_else(counters::Counters::default, |held| (*held).clone()),
        };
        bevy::log::trace!(
            target: "verdigris::603.10",
            permanent = ?permanent,
            on_battlefield = last_known.characteristics.on_battlefield,
            power_toughness = ?last_known.characteristics.power_toughness,
            "snapshot last known"
        );
        before_sba.insert(permanent, last_known);
        count = count.saturating_add(1);
    }
    bevy::log::trace!(target: "verdigris::603.10", count, "snapshot last known complete");
}

use bevy::prelude::{Entity, Query, ResMut, With};

use crate::cards;
use crate::counters;
use crate::rules;
use crate::zones;

type Permanents<'w, 's> =
    Query<'w, 's, (Entity, Option<&'static counters::Counters>), With<cards::OnBattlefield>>;

pub fn snapshot_last_known_in_settle_events(
    permanents: Permanents<'_, '_>,
    answers: rules::Rules,
    mut before_sba: ResMut<zones::LastKnownBeforeStateBasedActions>,
) {
    let mut filled = 0usize;
    for (permanent, held) in &permanents {
        if before_sba.contains_key(&permanent) {
            continue;
        }
        let last_known = zones::LastKnown {
            characteristics: answers.characteristics(permanent, false),
            counters: held.map_or_else(counters::Counters::default, |held| (*held).clone()),
        };
        bevy::log::trace!(
            target: "verdigris::603.10",
            permanent = ?permanent,
            "snapshot last known before settle"
        );
        before_sba.insert(permanent, last_known);
        filled = filled.saturating_add(1);
    }
    bevy::log::trace!(target: "verdigris::603.10", filled, "settle snapshot complete");
}

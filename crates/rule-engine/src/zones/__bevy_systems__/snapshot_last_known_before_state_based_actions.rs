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
    for (permanent, held) in &permanents {
        before_sba.insert(
            permanent,
            zones::LastKnown {
                characteristics: answers.characteristics(permanent),
                counters: held.map_or_else(counters::Counters::default, |held| (*held).clone()),
            },
        );
    }
}

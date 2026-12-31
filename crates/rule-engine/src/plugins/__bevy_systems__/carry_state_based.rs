use bevy::prelude::In;

use crate::plugins::{Actor, traits::into_outcome::IntoOutcome};
use crate::rules;

pub fn carry_state_based<Out: IntoOutcome>(In(out): In<Out>, mut actor: Actor) {
    actor.carry_outcome(out.into_outcome(), rules::EventId("plugin/added-rule"));
}

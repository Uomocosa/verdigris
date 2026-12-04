use bevy::prelude::Entity;

use crate::cards;
use crate::players;
use crate::rules;

pub fn controls_creature(
    answers: &rules::Rules,
    entity: Entity,
    viewer: players::PlayerId,
) -> bool {
    answers.entities.get(entity).is_ok_and(|found| {
        found.get::<cards::Creature>().is_some()
            && found.get::<cards::Controller>().is_some_and(|controller| **controller == viewer)
    })
}

// no test_usage necessary

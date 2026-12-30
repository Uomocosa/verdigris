use bevy::prelude::{Commands, MessageReader, MessageWriter, ResMut};

use crate::Did;
use crate::May;
use crate::StateBasedActionsPerformed;
use crate::rules;
use crate::rules::traits::then_announce_ext::ThenAnnounceExt;
use magic_vocabulary::logic::event::Event;

pub fn hooks_on_did<E: Event>(
    mut happened: MessageReader<Did<E>>,
    mut commands: Commands,
    mut asks: MessageWriter<May<E>>,
    mut state_based_actions_performed: ResMut<StateBasedActionsPerformed>,
    answers: rules::Rules,
) {
    for event in happened.read() {
        for (then, cause) in answers.hooks(&**event) {
            then.announce_with_cause(
                &**event,
                cause,
                &answers,
                &mut commands,
                &mut asks,
                &mut state_based_actions_performed,
            );
        }
    }
}

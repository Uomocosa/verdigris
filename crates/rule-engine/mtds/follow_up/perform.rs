use bevy::prelude::Commands;

use crate::events;
use crate::rules;
use vocabulary::logic;

pub fn perform(
    follow_up: &rules::FollowUp,
    effect: &logic::Effect,
    answers: &rules::Rules,
    commands: &mut Commands,
) {
    let event = events::AbilityContext {
        spell_or_ability: follow_up.source,
    };
    let context = follow_up.context(&event, answers);
    rules::EffectPerformer.perform_and_write(effect, &context, commands, &[]);
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Commands;

    use crate::Attempt;
    use crate::events;
    use crate::testing::*;
    use crate::{effects, rules};
    use vocabulary::logic::event::Event as _;

    use super::perform;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _]) = MockGame::new([P1, P2]);
        let follow_up = rules::FollowUp {
            source: *p1,
            player: p1.id,
            cause: events::Draw::ID,
            created: Vec::new(),
            pair: None,
            battlefield_target: None,
            is_agreed: false,
            replaces_controller_only_if_placeholder: false,
        };
        game.app
            .world_mut()
            .run_system_once(move |mut commands: Commands, answers: rules::Rules| {
                perform(&follow_up, &effects::draw(1), &answers, &mut commands);
            })
            .unwrap();
        game.app
            .world_mut()
            .run_system_once(
                move |mut draws: bevy::prelude::MessageReader<Attempt<events::Draw>>| {
                    assert!(draws.read().any(|draw| draw.amount == 1));
                },
            )
            .unwrap();
    }
}

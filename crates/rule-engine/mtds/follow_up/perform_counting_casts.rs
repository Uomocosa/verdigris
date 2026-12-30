use bevy::prelude::Commands;

use crate::events;
use crate::rules;
use magic_vocabulary::logic;

pub fn perform_counting_casts(
    follow_up: &rules::FollowUp,
    effect: &logic::Effect,
    answers: &rules::Rules,
    commands: &mut Commands,
) -> u32 {
    let event = events::AbilityContext {
        spell_or_ability: follow_up.source,
    };
    let context = follow_up.context(&event, answers);
    follow_up.perform_counting_casts_with_context(effect, &context, commands)
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Commands;

    use crate::Attempt;
    use crate::events;
    use crate::testing::*;
    use crate::{effects, rules};
    use magic_vocabulary::logic::event::Event as _;

    use super::perform_counting_casts;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _]) = MockGame::new([P1, P2]);
        let follow_up = rules::FollowUp::new(*p1, p1.id, events::Draw::ID, Vec::new());
        game.app
            .world_mut()
            .run_system_once(move |mut commands: Commands, answers: rules::Rules| {
                let casts =
                    perform_counting_casts(&follow_up, &effects::draw(1), &answers, &mut commands);
                assert_eq!(casts, 0);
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

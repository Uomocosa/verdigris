use bevy::prelude::{Commands, Entity};

use crate::events;
use crate::rules;
use vocabulary::logic;

pub fn perform_with_life_lost_by_previous_effect(
    follow_up: &rules::FollowUp,
    effect: &logic::Effect,
    answers: &rules::Rules,
    commands: &mut Commands,
    spell_or_ability: Entity,
    life_lost_by_previous_effect: u32,
) {
    let event = events::AbilityContext { spell_or_ability };
    let mut context = follow_up.context(&event, answers);
    context.life_lost_by_previous_effect = life_lost_by_previous_effect;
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

    use super::perform_with_life_lost_by_previous_effect;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _]) = MockGame::new([P1, P2]);
        let follow_up = rules::FollowUp::new(*p1, p1.id, events::Draw::ID, Vec::new());
        game.app
            .world_mut()
            .run_system_once(move |mut commands: Commands, answers: rules::Rules| {
                perform_with_life_lost_by_previous_effect(
                    &follow_up,
                    &effects::draw(1),
                    &answers,
                    &mut commands,
                    *p1,
                    3,
                );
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

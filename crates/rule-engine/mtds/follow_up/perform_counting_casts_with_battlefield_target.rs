use bevy::prelude::{Commands, Entity};

use crate::events;
use crate::rules;
use vocabulary::logic;

pub fn perform_counting_casts_with_battlefield_target(
    follow_up: &rules::FollowUp,
    effect: &logic::Effect,
    answers: &rules::Rules,
    commands: &mut Commands,
    battlefield_target: Option<Entity>,
) -> u32 {
    let event = events::AbilityContext {
        spell_or_ability: follow_up.source,
    };
    let mut context = follow_up.context(&event, answers);
    context.battlefield_target = battlefield_target;
    let outputs = rules::EffectPerformer.perform(effect, &context);
    let casts = outputs
        .iter()
        .filter(|output| {
            matches!(
                output,
                rules::EffectOutput::Event(rules::AnyEvent::CastDuringResolution(_))
            )
        })
        .count();
    for output in outputs {
        let _ = output.write(commands, &[]);
    }
    u32::try_from(casts).unwrap_or(u32::MAX)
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

    use super::perform_counting_casts_with_battlefield_target;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _]) = MockGame::new([P1, P2]);
        let follow_up = rules::FollowUp::new(*p1, p1.id, events::Draw::ID, Vec::new());
        game.app
            .world_mut()
            .run_system_once(move |mut commands: Commands, answers: rules::Rules| {
                let casts = perform_counting_casts_with_battlefield_target(
                    &follow_up,
                    &effects::draw(1),
                    &answers,
                    &mut commands,
                    Some(*p1),
                );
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

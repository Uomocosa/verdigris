use bevy::prelude::Commands;

use crate::rules;
use magic_vocabulary::logic;
use magic_vocabulary::logic::event::Event;

pub fn perform_counting_casts_with_context<E: Event>(
    _follow_up: &rules::FollowUp,
    effect: &logic::Effect,
    context: &rules::EffectContext<'_, E>,
    commands: &mut Commands,
) -> u32 {
    let outputs = rules::EffectPerformer.perform(effect, context);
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
    use magic_vocabulary::logic::event::Event as _;

    use super::perform_counting_casts_with_context;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _]) = MockGame::new([P1, P2]);
        let follow_up = rules::FollowUp::new(*p1, p1.id, events::Draw::ID, Vec::new());
        let event = events::AbilityContext {
            spell_or_ability: *p1,
        };
        game.app
            .world_mut()
            .run_system_once(move |mut commands: Commands, answers: rules::Rules| {
                let mut context = follow_up.context(&event, &answers);
                context.battlefield_target = Some(*p1);
                let casts = perform_counting_casts_with_context(
                    &follow_up,
                    &effects::draw(1),
                    &context,
                    &mut commands,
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

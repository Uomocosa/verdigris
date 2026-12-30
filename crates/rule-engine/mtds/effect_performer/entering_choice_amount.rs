use magic_vocabulary::logic;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

use crate::events;
use crate::rules;

pub fn entering_choice_amount<E: Event>(
    _performer: &rules::EffectPerformer,
    context: &rules::EffectContext<'_, E>,
    id: terms::KeywordId,
    instance: u32,
    of: terms::ArgRef,
) -> u32 {
    let entity = context
        .answers
        .resolve(of, context.event)
        .or_else(|| {
            (of == terms::ArgRef::SourceOf(events::AbilityContext::SPELL_OR_ABILITY))
                .then_some(logic::ArgValue::Entity(context.source))
        })
        .and_then(|value| match value {
            logic::ArgValue::Entity(entity) => Some(entity),
            logic::ArgValue::ObjectOrPlayer(found) => Some(found.entity()),
            logic::ArgValue::Player(player) => Some(*player),
            logic::ArgValue::Entities(entities) => entities.first().copied(),
            logic::ArgValue::Amount(_)
            | logic::ArgValue::Event(_)
            | logic::ArgValue::Counter(_) => None,
        });
    entity.map_or(0, |found| {
        context.answers.entering_choice_count(id, instance, Some(found))
    })
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::events;
    use crate::players;
    use crate::rules;
    use crate::rules::EffectContext;
    use crate::testing::*;
    use magic_vocabulary::THIS;
    use magic_vocabulary::terms;

    use super::entering_choice_amount;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _]) = MockGame::new([P1, P2]);
        let player: players::PlayerId = p1.id;
        let event = events::Draw {
            drawn: Vec::new(),
            player,
            amount: 1,
            cause: rules::EventId("121.1/draw"),
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let context = EffectContext::for_event(&event, &answers, &[], &[]);
                assert_eq!(
                    entering_choice_amount(
                        &rules::EffectPerformer,
                        &context,
                        terms::KeywordId("702.82/devour"),
                        0,
                        THIS.into(),
                    ),
                    0
                );
            })
            .unwrap();
    }
}

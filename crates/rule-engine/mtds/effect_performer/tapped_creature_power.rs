use bevy::prelude::Entity;
use magic_vocabulary::logic;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

use crate::events;
use crate::rules;
use crate::stack;

pub fn tapped_creature_power<E: Event>(
    _performer: &rules::EffectPerformer,
    context: &rules::EffectContext<'_, E>,
) -> u32 {
    let stack_object = context
        .answers
        .resolve(
            terms::ArgRef::Arg(events::AbilityContext::SPELL_OR_ABILITY),
            context.event,
        )
        .and_then(|value| match value {
            logic::ArgValue::Entity(entity) => Some(entity),
            logic::ArgValue::ObjectOrPlayer(found) => Some(found.entity()),
            _ => None,
        });
    let chosen: Vec<Entity> = stack_object
        .and_then(|object| context.answers.entities.get(object).ok())
        .and_then(|found| found.get::<stack::TapOthersChosen>())
        .map_or_else(Vec::new, |chosen| chosen.creatures.clone());
    let power: u32 = chosen
        .iter()
        .map(|creature| {
            context
                .answers
                .characteristics(*creature, true)
                .power_toughness
                .map_or(0, |pt| u32::try_from(pt.power).unwrap_or(0))
        })
        .sum();
    bevy::log::trace!(
        target: "verdigris::608.2h",
        ?stack_object,
        ?chosen,
        power,
        "tapped creature power read for the resolving ability"
    );
    power
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::events;
    use crate::players;
    use crate::rules;
    use crate::rules::EffectContext;
    use crate::testing::*;

    use super::tapped_creature_power;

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
                assert_eq!(tapped_creature_power(&rules::EffectPerformer, &context), 0);
            })
            .unwrap();
    }
}

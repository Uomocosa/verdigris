use bevy::prelude::Entity;

use crate::cards;
use crate::players;
use crate::rules;
use magic_vocabulary::logic::ArgValue;
use magic_vocabulary::logic::event::Event;

pub fn for_event<'a, E: Event>(
    event: &'a E,
    answers: &'a rules::Rules<'a, 'a>,
    applied: &'a [rules::ReplacementInstance],
    players: &'a [players::PlayerId],
) -> rules::EffectContext<'a, E> {
    let holder = answers.resolve(E::HOLDER, event);
    let source = applied
        .last()
        .map(|instance| instance.source)
        .or_else(|| match holder {
            Some(ArgValue::Entity(entity)) => Some(entity),
            Some(ArgValue::ObjectOrPlayer(found)) => Some(found.entity()),
            Some(ArgValue::Player(player)) => Some(*player),
            _ => None,
        })
        .or_else(|| {
            E::args().iter().find_map(|id| match event.arg(*id) {
                Some(ArgValue::Entity(entity)) => Some(entity),
                Some(ArgValue::ObjectOrPlayer(found)) => Some(found.entity()),
                _ => None,
            })
        })
        .unwrap_or(Entity::PLACEHOLDER);
    let controller =
        E::args()
            .iter()
            .find_map(|id| match event.arg(*id) {
                Some(ArgValue::Player(player)) => Some(player),
                _ => None,
            })
            .or_else(|| {
                answers.entities.get(source).ok().and_then(|entity| {
                    entity.get::<cards::Controller>().map(|controller| **controller)
                })
            })
            .unwrap_or(players::PlayerId(Entity::PLACEHOLDER));
    rules::EffectContext {
        pair: applied.last().and_then(|instance| instance.pair),
        agreed: false,
        source,
        controller,
        chosen_target: None,
        chosen_targets: Vec::new(),
        battlefield_target: None,
        created: Vec::new(),
        players,
        event,
        hooked: Some(event),
        answers,
        applied,
        cause: E::ID,
        life_lost_by_previous_effect: 0,
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::events;
    use crate::rules;
    use crate::testing::*;

    use super::for_event;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _]) = MockGame::new([P1, P2]);
        let player = p1.id;
        let event = events::Draw {
            drawn: Vec::new(),
            player,
            amount: 1,
            cause: rules::EventId("121.1/draw"),
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let context = for_event(&event, &answers, &[], &[]);
                assert_eq!(context.source, *player);
                assert_eq!(context.controller, player);
            })
            .unwrap();
    }
}

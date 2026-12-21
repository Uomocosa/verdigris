use crate::players;
use crate::rules;
use vocabulary::logic::event::Event;

pub fn other_opponents<E: Event>(
    _performer: &rules::EffectPerformer,
    context: &rules::EffectContext<'_, E>,
) -> Vec<players::PlayerId> {
    let defending = context
        .answers
        .resolve(vocabulary::terms::arg_ref::DEFENDING_PLAYER, context.event)
        .and_then(|value| value.player());
    let in_turn_order: Vec<players::PlayerId> = if context.players.is_empty() {
        context
            .answers
            .entities
            .iter()
            .find_map(|entity| entity.get::<vocabulary::logic::TurnOrder>())
            .map_or_else(
                || {
                    context
                        .answers
                        .entities
                        .iter()
                        .filter(bevy::prelude::EntityRef::contains::<players::Player>)
                        .map(|entity| players::PlayerId(entity.id()))
                        .collect()
                },
                |order| order.to_vec(),
            )
    } else {
        context.players.to_vec()
    };
    in_turn_order
        .into_iter()
        .filter(|candidate| {
            *candidate != context.controller
                && Some(*candidate) != defending
                && context
                    .answers
                    .entities
                    .get(**candidate)
                    .is_ok_and(|entity| entity.get::<players::LeftTheGame>().is_none())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::events;
    use crate::rules;
    use crate::testing::*;

    use super::other_opponents;

    #[test]
    fn test_usage() {
        let (mut game, [p1, p2, p3]) = MockGame::new([P1, P2, P3]);
        let event = events::Draw {
            drawn: Vec::new(),
            player: p1.id,
            amount: 1,
            cause: rules::EventId("121.1/draw"),
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let context = rules::EffectContext::for_event(&event, &answers, &[], &[]);
                let others = other_opponents(&rules::EffectPerformer, &context);
                assert_eq!(others, vec![p2.id, p3.id]);
            })
            .unwrap();
    }
}

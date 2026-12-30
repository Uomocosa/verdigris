use crate::players;
use crate::rules;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

pub fn attacking_player<E: Event>(
    _performer: &rules::EffectPerformer,
    reference: &terms::ArgRef,
    context: &rules::EffectContext<'_, E>,
) -> Option<players::PlayerId> {
    context.answers.resolve(*reference, context.event).and_then(|value| value.player()).or_else(
        || {
            (*reference == terms::ArgRef::EachPlayer)
                .then(|| context.players.first().copied())
                .flatten()
        },
    )
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::terms;

    use super::attacking_player;

    #[test]
    fn test_usage() {
        let (mut game, [_, p2]) = MockGame::new([P1, P2]);
        let event = events::Draw {
            drawn: Vec::new(),
            player: p2.id,
            amount: 1,
            cause: rules::EventId("121.1/draw"),
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let players = [p2.id];
                let context = rules::EffectContext::for_event(&event, &answers, &[], &players);
                assert_eq!(
                    attacking_player(
                        &rules::EffectPerformer,
                        &terms::ArgRef::EachPlayer,
                        &context
                    ),
                    Some(p2.id),
                    "EachPlayer resolves to the round's player"
                );
                assert_eq!(
                    attacking_player(&rules::EffectPerformer, &terms::ArgRef::Created, &context),
                    None,
                    "a reference that names no player finds none"
                );
            })
            .unwrap();
    }
}

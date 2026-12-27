use crate::events;
use crate::players;
use crate::rules;
use vocabulary::logic::event::Event;
use vocabulary::terms;

pub fn perform_shuffle_effects<E: Event>(
    _performer: &rules::EffectPerformer,
    context: &rules::EffectContext<'_, E>,
    affected: &[players::PlayerId],
    cause: rules::EventId,
    zone: &terms::Zone,
) -> Vec<rules::EffectOutput> {
    let controller_only = [context.controller];
    let affected = if affected.is_empty() {
        &controller_only[..]
    } else {
        affected
    };
    affected
        .iter()
        .map(|player| {
            rules::EffectOutput::Event(rules::AnyEvent::Shuffle(events::Shuffle {
                player: *player,
                cause,
                source: context.source,
                zone: *zone,
            }))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::LIBRARY;
    use crate::YOU;
    use crate::events;
    use crate::rules;
    use crate::testing::*;

    use super::perform_shuffle_effects;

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
                let context = rules::EffectContext::for_event(&event, &answers, &[], &[]);
                let outputs = perform_shuffle_effects(
                    &rules::EffectPerformer,
                    &context,
                    &[player],
                    rules::EventId("608.2/resolve"),
                    &LIBRARY.of(YOU),
                );
                assert_eq!(outputs.len(), 1);
                let rules::EffectOutput::Event(rules::AnyEvent::Shuffle(shuffled)) = &outputs[0]
                else {
                    panic!("expected one shuffle output");
                };
                assert_eq!(shuffled.player, player);
                let bare = perform_shuffle_effects(
                    &rules::EffectPerformer,
                    &context,
                    &[],
                    rules::EventId("608.2/resolve"),
                    &LIBRARY.of(YOU),
                );
                assert_eq!(bare.len(), 1);
                let rules::EffectOutput::Event(rules::AnyEvent::Shuffle(shuffled)) = &bare[0]
                else {
                    panic!("expected one shuffle output");
                };
                assert_eq!(shuffled.player, context.controller);
            })
            .unwrap();
    }
}

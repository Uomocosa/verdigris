use crate::events;
use crate::rules;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

pub fn reveal_objects<E: Event>(
    performer: &rules::EffectPerformer,
    context: &rules::EffectContext<'_, E>,
    reference: &terms::ArgRef,
    cause: rules::EventId,
) -> Vec<rules::EffectOutput> {
    let cards = performer.referenced_objects(context, reference);
    if cards.is_empty() {
        return Vec::new();
    }
    vec![rules::EffectOutput::Event(rules::AnyEvent::Reveal(
        events::Reveal {
            player: context.controller,
            cards,
            cause,
            source: context.source,
            spell: performer.spell_of(context),
        },
    ))]
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Entity;

    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::terms;

    use super::reveal_objects;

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
                let empty = reveal_objects(
                    &rules::EffectPerformer,
                    &context,
                    &terms::ArgRef::Arg(events::Draw::PLAYER),
                    rules::EventId("701.20a/reveal"),
                );
                assert!(empty.is_empty());
                let token = Entity::from_raw_u32(1).unwrap();
                let bound = context.with_created(vec![token]);
                let outputs = reveal_objects(
                    &rules::EffectPerformer,
                    &bound,
                    &terms::ArgRef::Created,
                    rules::EventId("701.20a/reveal"),
                );
                assert_eq!(outputs.len(), 1);
                let rules::EffectOutput::Event(rules::AnyEvent::Reveal(revealed)) = &outputs[0]
                else {
                    panic!("expected Reveal event");
                };
                assert_eq!(revealed.cards, vec![token]);
                assert_eq!(revealed.player, player);
            })
            .unwrap();
    }
}

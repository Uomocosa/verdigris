use crate::cards;
use crate::rules;
use vocabulary::logic::event::Event;
use vocabulary::terms;

pub fn exile_objects<E: Event>(
    performer: &rules::EffectPerformer,
    context: &rules::EffectContext<'_, E>,
    reference: &terms::ArgRef,
    cause: rules::EventId,
    then: Option<&vocabulary::logic::Effect>,
) -> Vec<rules::EffectOutput> {
    performer
        .referenced_objects(context, reference)
        .into_iter()
        .filter_map(|object| {
            let owner = context
                .answers
                .entities
                .get(object)
                .ok()
                .and_then(|entity| entity.get::<cards::Owner>())
                .map(|owner| **owner)?;
            bevy::log::trace!(
                target: "verdigris::607.1",
                object = ?object,
                source = ?context.source,
                pair = ?context.pair,
                "607.2a: exiling with the resolving ability's pair"
            );
            let from_entity = context.answers.in_zone.get(object).ok().map(|in_zone| **in_zone)?;
            let to_entity =
                context.answers.zone_entity(terms::Zone::Exile, context.event, owner)?;
            Some(rules::EffectOutput::Event(rules::AnyEvent::MoveToZone(
                performer.exile_move(context, object, from_entity, to_entity, cause, then),
            )))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use vocabulary::terms;

    use super::exile_objects;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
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
                let outputs = exile_objects(
                    &rules::EffectPerformer,
                    &context,
                    &terms::ArgRef::Arg(events::Draw::PLAYER),
                    rules::EventId("702.116a/exile"),
                    None,
                );
                assert!(outputs.is_empty());
                let outputs = exile_objects(
                    &rules::EffectPerformer,
                    &context,
                    &terms::ArgRef::Entity(*bears),
                    rules::EventId("702.116a/exile"),
                    None,
                );
                assert_eq!(outputs.len(), 1);
                let follow_up = vocabulary::card_text::draw(1);
                let outputs = exile_objects(
                    &rules::EffectPerformer,
                    &context,
                    &terms::ArgRef::Entity(*bears),
                    rules::EventId("702.116a/exile"),
                    Some(&follow_up),
                );
                let rules::EffectOutput::Event(rules::AnyEvent::MoveToZone(moved)) = &outputs[0]
                else {
                    panic!("exile announces a move");
                };
                assert_eq!(
                    moved.then.as_deref(),
                    Some(&follow_up),
                    "each exiled object's move carries the follow-up"
                );
            })
            .unwrap();
        Ok(())
    }
}

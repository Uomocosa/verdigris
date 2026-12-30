use crate::FACE_DOWN;
use crate::cards;
use crate::rules;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

pub fn exile_objects<E: Event>(
    performer: &rules::EffectPerformer,
    context: &rules::EffectContext<'_, E>,
    reference: &terms::ArgRef,
    cause: rules::EventId,
    then: Option<&magic_vocabulary::logic::Effect>,
) -> Vec<rules::EffectOutput> {
    let objects: Vec<_> = performer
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
            let from_entity = context.answers.in_zone.get(object).ok().map(|in_zone| **in_zone)?;
            let to_entity =
                context.answers.zone_entity(terms::Zone::Exile, context.event, owner)?;
            Some((object, from_entity, to_entity))
        })
        .collect();
    let marks_face_down = then.is_some_and(|follow_up| {
        follow_up.kind == terms::EffectKind::BecomeDesignation(FACE_DOWN)
            && follow_up.then.is_none()
            && follow_up.follow_ups.iter().all(Option::is_none)
    });
    let then = then.filter(|_| objects.len() == 1 || marks_face_down);
    objects
        .into_iter()
        .map(|(object, from_entity, to_entity)| {
            bevy::log::trace!(
                target: "verdigris::607.1",
                object = ?object,
                source = ?context.source,
                pair = ?context.pair,
                "607.2a: exiling with the resolving ability's pair"
            );
            rules::EffectOutput::Event(rules::AnyEvent::MoveToZone(performer.exile_move(
                context,
                object,
                from_entity,
                to_entity,
                cause,
                then,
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
    use magic_vocabulary::terms;

    use super::exile_objects;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) =
            MockGame::new([P1.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS]), P2]);
        let [first, second] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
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
                    &terms::ArgRef::Entity(*first),
                    rules::EventId("702.116a/exile"),
                    None,
                );
                assert_eq!(outputs.len(), 1);
                let follow_up = magic_vocabulary::card_text::draw(1);
                let outputs = exile_objects(
                    &rules::EffectPerformer,
                    &context,
                    &terms::ArgRef::Entity(*first),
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
                    "the follow-up travels on the move when one object moves"
                );
                let made = context.with_created(vec![*first, *second]);
                let both = exile_objects(
                    &rules::EffectPerformer,
                    &made,
                    &terms::ArgRef::Created,
                    rules::EventId("702.116a/exile"),
                    Some(&follow_up),
                );
                assert_eq!(both.len(), 2);
                for output in &both {
                    let rules::EffectOutput::Event(rules::AnyEvent::MoveToZone(moved)) = output
                    else {
                        panic!("exile announces a move");
                    };
                    assert_eq!(
                        moved.then, None,
                        "no move carries the follow-up when several objects move: it runs once"
                    );
                }
                let exiled: magic_vocabulary::logic::Effect =
                    magic_vocabulary::card_text::exile(magic_vocabulary::THIS).into();
                let mark =
                    exiled.face_down().then.expect("406.3: the face-down mark is the follow-up");
                let facedown = exile_objects(
                    &rules::EffectPerformer,
                    &made,
                    &terms::ArgRef::Created,
                    rules::EventId("702.116a/exile"),
                    Some(&mark),
                );
                assert_eq!(facedown.len(), 2);
                for output in &facedown {
                    let rules::EffectOutput::Event(rules::AnyEvent::MoveToZone(moved)) = output
                    else {
                        panic!("exile announces a move");
                    };
                    assert_eq!(
                        moved.then.as_deref(),
                        Some(&*mark),
                        "the 406.3 face-down mark travels on every move"
                    );
                }
            })
            .unwrap();
        Ok(())
    }
}

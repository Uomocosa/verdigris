use bevy::prelude::Entity;
use magic_vocabulary::logic;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

use crate::events;
use crate::rules;

pub fn exile_move<E: Event>(
    performer: &rules::EffectPerformer,
    context: &rules::EffectContext<'_, E>,
    target: Entity,
    from: Entity,
    to: Entity,
    cause: rules::EventId,
    then: Option<&logic::Effect>,
) -> events::MoveToZone {
    bevy::log::trace!(
        target: "verdigris::607.1",
        target = ?target,
        source = ?context.source,
        pair = ?context.pair,
        "607.2a: exiling with the resolving ability's pair"
    );
    events::MoveToZone {
        object: target,
        from: Some(from),
        to,
        cause,
        counters: Vec::new(),
        is_entering_tapped: false,
        enters_face: None,
        library_position: None,
        then: then.map(|follow_up| {
            Box::new(performer.bind_then_source(follow_up, context.source, context.chosen_target))
        }),
        exiled_by: context.pair.map(|pair| terms::ExileLink {
            source: context.source,
            pair,
        }),
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::terms;

    use super::exile_move;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let bears = *bears;
        let event = events::Draw {
            drawn: Vec::new(),
            player: p1.id,
            amount: 1,
            cause: rules::EventId("121.1/draw"),
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let mut context = rules::EffectContext::for_event(&event, &answers, &[], &[]);
                context.source = bears;
                context.pair = Some(terms::LinkPair(0));
                let moved = exile_move(
                    &rules::EffectPerformer,
                    &context,
                    bears,
                    bears,
                    bears,
                    rules::EventId("701.13a/exile"),
                    None,
                );
                assert_eq!(
                    moved.exiled_by,
                    Some(terms::ExileLink {
                        source: bears,
                        pair: terms::LinkPair(0)
                    })
                );
            })
            .unwrap();
        Ok(())
    }
}

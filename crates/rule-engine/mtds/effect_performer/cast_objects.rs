use crate::events;
use crate::rules;
use vocabulary::logic::event::Event;
use vocabulary::terms;

pub fn cast_objects<E: Event>(
    performer: &rules::EffectPerformer,
    context: &rules::EffectContext<'_, E>,
    reference: &terms::ArgRef,
    cause: rules::EventId,
) -> Vec<rules::EffectOutput> {
    let objects = performer.referenced_objects(context, reference);
    bevy::log::trace!(target: "verdigris::608.2g", reference = ?reference, objects = ?objects, source = ?context.source, controller = ?context.controller, "608.2g: casting the named objects during resolution");
    let terms::EventId(cause_id) = cause;
    objects
        .into_iter()
        .map(|card| {
            let from = context
                .answers
                .in_zone
                .get(card)
                .ok()
                .and_then(|zone| context.answers.zones.get(**zone).ok())
                .map_or(terms::ZoneName::Exile, |(_, name, _)| *name);
            rules::EffectOutput::Event(rules::AnyEvent::CastDuringResolution(
                events::CastDuringResolution {
                    card,
                    player: context.controller,
                    cause,
                    source: context.source,
                    cost: Some(terms::AlternativeCost::mana_only(
                        terms::KeywordId(cause_id),
                        vocabulary::logic::Cost::default(),
                        from,
                    )),
                    cast: false,
                    agreed: context.agreed,
                },
            ))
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

    use super::cast_objects;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let event = events::Draw {
            drawn: Vec::new(),
            player: p1.id,
            amount: 1,
            cause: rules::EventId("121.1/draw"),
        };
        let _ = game.app.world_mut().run_system_once(move |answers: rules::Rules| {
            let context = rules::EffectContext::for_event(&event, &answers, &[], &[]);
            let outputs = cast_objects(
                &rules::EffectPerformer,
                &context,
                &terms::ArgRef::Entity(*bears),
                rules::EventId("702.60/ripple"),
            );
            assert_eq!(outputs.len(), 1);
            let rules::EffectOutput::Event(rules::AnyEvent::CastDuringResolution(announced)) =
                &outputs[0]
            else {
                panic!("expected a cast during resolution");
            };
            assert_eq!(
                announced.cost.as_ref().map(|cost| cost.from),
                Some(terms::ZoneName::Battlefield),
                "608.2g: the card is cast from the zone it is in"
            );
        });
        Ok(())
    }
}

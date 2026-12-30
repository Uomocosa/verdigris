use bevy::prelude::Entity;

use crate::events;
use crate::rules;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

pub fn perform_permanent_effects<E: Event>(
    performer: &rules::EffectPerformer,
    kind: &terms::EffectKind,
    context: &rules::EffectContext<'_, E>,
    permanent_target: Option<Entity>,
    cause: rules::EventId,
) -> Vec<rules::EffectOutput> {
    let mut outputs = Vec::new();
    let zone_of = |card: Entity| {
        context
            .answers
            .in_zone
            .get(card)
            .ok()
            .and_then(|zone| context.answers.zones.get(**zone).ok())
            .map_or(terms::ZoneName::Exile, |(_, name, _)| *name)
    };
    match kind {
        terms::EffectKind::CastWithoutPaying => {
            if let Some(card) = permanent_target {
                outputs.push(rules::EffectOutput::Event(
                    rules::AnyEvent::CastDuringResolution(events::CastDuringResolution {
                        card,
                        player: context.controller,
                        cause,
                        source: context.source,
                        from: zone_of(card),
                        payment: terms::Payment::WithoutPayingManaCost,
                        cast: false,
                        agreed: context.agreed,
                    }),
                ));
            }
        }
        terms::EffectKind::CastForAlternativeCost(alternative) => {
            if let Some(card) = permanent_target {
                let from = alternative.from.unwrap_or_else(|| zone_of(card));
                outputs.push(rules::EffectOutput::Event(
                    rules::AnyEvent::CastDuringResolution(events::CastDuringResolution {
                        card,
                        player: context.controller,
                        cause,
                        source: context.source,
                        from,
                        payment: terms::Payment::Instead(alternative.clone()),
                        cast: false,
                        agreed: context.agreed,
                    }),
                ));
            }
        }
        terms::EffectKind::LinkObjects { to, designation } => {
            if let (Some(object), Some(to)) = (
                permanent_target,
                performer.referenced_objects(context, to).first().copied(),
            ) {
                outputs.push(rules::EffectOutput::Event(rules::AnyEvent::LinkObjects(
                    events::LinkObjects {
                        object,
                        to,
                        designation: *designation,
                        cause,
                    },
                )));
            }
        }
        terms::EffectKind::Pair { partner } => {
            if let (Some(object), Some(partner)) = (
                permanent_target,
                performer.referenced_objects(context, partner).first().copied(),
            ) {
                outputs.push(rules::EffectOutput::Event(rules::AnyEvent::Pair(
                    events::Pair {
                        object,
                        partner,
                        player: context.controller,
                        cause,
                    },
                )));
            }
        }
        terms::EffectKind::BecomeDesignation(designation) => {
            if let Some(object) = permanent_target {
                outputs.push(rules::EffectOutput::Event(
                    rules::AnyEvent::BecomeDesignation(events::BecomeDesignation {
                        object,
                        designation: *designation,
                        cause,
                    }),
                ));
            }
        }
        _ => {}
    }
    outputs
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Entity;

    use crate::BATTLEFIELD;
    use crate::cards;
    use crate::events;
    use crate::rules;
    use crate::rules::EffectContext;
    use crate::testing::*;
    use magic_vocabulary::keywords::r702_185a_warp::WARPED;
    use magic_vocabulary::terms;

    use super::perform_permanent_effects;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let source = Entity::from(bears);
        let event = events::Draw {
            drawn: Vec::new(),
            player: p1.id,
            amount: 1,
            cause: rules::EventId("121.1/draw"),
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let context = EffectContext::for_event(&event, &answers, &[], &[]);
                let outputs = perform_permanent_effects(
                    &rules::EffectPerformer,
                    &terms::EffectKind::BecomeDesignation(WARPED),
                    &context,
                    Some(source),
                    rules::EventId("702.185a/warp"),
                );
                assert_eq!(outputs.len(), 1);
                let rules::EffectOutput::Event(rules::AnyEvent::BecomeDesignation(designated)) =
                    &outputs[0]
                else {
                    panic!("becoming a designation announces an event");
                };
                assert_eq!(
                    *designated,
                    events::BecomeDesignation {
                        object: source,
                        designation: WARPED,
                        cause: rules::EventId("702.185a/warp"),
                    }
                );
                let outputs = perform_permanent_effects(
                    &rules::EffectPerformer,
                    &terms::EffectKind::CastWithoutPaying,
                    &context,
                    Some(source),
                    rules::EventId("702.88a/rebound"),
                );
                assert_eq!(outputs.len(), 1);
                let rules::EffectOutput::Event(rules::AnyEvent::CastDuringResolution(free_cast)) =
                    &outputs[0]
                else {
                    panic!("casting without paying announces an event");
                };
                assert_eq!(
                    *free_cast,
                    events::CastDuringResolution {
                        card: source,
                        player: context.controller,
                        cause: rules::EventId("702.88a/rebound"),
                        source: context.source,
                        from: terms::ZoneName::Battlefield,
                        payment: terms::Payment::WithoutPayingManaCost,
                        cast: false,
                        agreed: false,
                    }
                );
                let alternative = terms::ActionCost::mana_only(
                    terms::KeywordId("702.35a/madness"),
                    cards::Mana::default(),
                    terms::ZoneName::Exile,
                );
                let outputs = perform_permanent_effects(
                    &rules::EffectPerformer,
                    &terms::EffectKind::CastForAlternativeCost(Box::new(alternative.clone())),
                    &context,
                    Some(source),
                    rules::EventId("702.35a/madness"),
                );
                assert_eq!(outputs.len(), 1);
                let rules::EffectOutput::Event(rules::AnyEvent::CastDuringResolution(for_cost)) =
                    &outputs[0]
                else {
                    panic!("casting for an alternative cost announces an event");
                };
                assert_eq!(
                    for_cost.payment,
                    terms::Payment::Instead(Box::new(alternative))
                );
                assert_eq!(for_cost.from, terms::ZoneName::Exile);
                assert!(
                    !for_cost.cast,
                    "nothing has been cast when the attempt is announced"
                );
                assert!(
                    perform_permanent_effects(
                        &rules::EffectPerformer,
                        &terms::EffectKind::CastWithoutPaying,
                        &context,
                        None,
                        rules::EventId("702.88a/rebound"),
                    )
                    .is_empty()
                );
            })
            .unwrap();
        Ok(())
    }
}

use bevy::prelude::Entity;

use crate::events;
use crate::rules;
use vocabulary::logic::event::Event;
use vocabulary::terms;

pub fn perform_exchange_effect<E: Event>(
    _performer: &rules::EffectPerformer,
    kind: &terms::EffectKind,
    context: &rules::EffectContext<'_, E>,
    object: Option<Entity>,
    cause: rules::EventId,
) -> Vec<rules::EffectOutput> {
    let Some(object) = object else {
        return Vec::new();
    };
    let terms::EffectKind::Exchange(filter) = kind else {
        return Vec::new();
    };
    let has_candidate = context.answers.entities.iter().any(|entity| {
        entity.id() != object && context.answers.eval(filter, context.event, Some(entity.id()))
    });
    if !has_candidate {
        bevy::log::debug!(
            target: "verdigris::701.12d",
            ?object,
            "exchange refused: no card matches the filter"
        );
        return Vec::new();
    }
    vec![rules::EffectOutput::Event(
        rules::AnyEvent::RequestExchange(events::ExchangeRequest {
            object,
            player: context.controller,
            source: context.source,
            filter: filter.clone(),
            cause,
        }),
    )]
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use vocabulary::card_text;
    use vocabulary::terms;

    use super::perform_exchange_effect;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) =
            MockGame::new([P1.battlefield([ARCANUM_WINGS]).hand([HOLY_STRENGTH]), P2]);
        let [wings] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ARCANUM_WINGS)?;
        let event = events::AbilityContext {
            spell_or_ability: *p1,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let mut context = rules::EffectContext::for_event(&event, &answers, &[], &[]);
                context.controller = p1.id;
                context.source = *wings;
                let filter = card_text::card()
                    & vocabulary::logic::Filter::subtype(vocabulary::AURA)
                    & vocabulary::logic::Filter::from_in_zone(vocabulary::HAND.of(vocabulary::YOU));
                let outputs = perform_exchange_effect(
                    &rules::EffectPerformer,
                    &terms::EffectKind::Exchange(filter.clone()),
                    &context,
                    Some(*wings),
                    rules::EventId("608.2/resolve"),
                );
                assert_eq!(outputs.len(), 1);
                let rules::EffectOutput::Event(rules::AnyEvent::RequestExchange(request)) =
                    &outputs[0]
                else {
                    panic!("expected an exchange request");
                };
                assert_eq!(request.object, *wings);
                assert_eq!(request.player, p1.id);
                assert_eq!(request.filter, filter);
            })
            .unwrap();
        Ok(())
    }
}

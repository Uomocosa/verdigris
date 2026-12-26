use crate::events;
use crate::players;
use crate::rules;
use vocabulary::logic;
use vocabulary::logic::event::Event;
use vocabulary::terms;

pub fn perform_choose_effect<E: Event>(
    performer: &rules::EffectPerformer,
    kind: &terms::EffectKind,
    context: &rules::EffectContext<'_, E>,
    affected: &[players::PlayerId],
    may: Option<terms::Subject>,
    cause: rules::EventId,
    amount: impl Fn(terms::Amount) -> u32,
    then: Option<&logic::Effect>,
) -> Vec<rules::EffectOutput> {
    let terms::EffectKind::Choose {
        count,
        filter,
        purpose,
    } = kind
    else {
        return Vec::new();
    };
    let wanted = amount(count.clone());
    let legal = context
        .answers
        .entities
        .iter()
        .filter(|entity| context.answers.eval(filter, context.event, Some(entity.id())))
        .count();
    if wanted == 0 || legal < usize::try_from(wanted).unwrap_or(usize::MAX) {
        return Vec::new();
    }
    let choosers: Vec<players::PlayerId> = match may {
        Some(terms::Subject::One(reference)) => {
            match context.answers.resolve(reference, context.event) {
                Some(logic::ArgValue::Player(player)) => vec![player],
                Some(logic::ArgValue::Entity(entity)) => vec![players::PlayerId(entity)],
                Some(logic::ArgValue::ObjectOrPlayer(found)) => {
                    vec![players::PlayerId(found.entity())]
                }
                _ => Vec::new(),
            }
        }
        Some(terms::Subject::Each(set)) => {
            let in_game: Vec<players::PlayerId> = context
                .answers
                .entities
                .iter()
                .filter_map(|entity| {
                    entity.get::<players::Player>().map(|_| players::PlayerId(entity.id()))
                })
                .collect();
            set.resolve(Some(context.controller), &in_game)
        }
        Some(terms::Subject::An(_)) => Vec::new(),
        None if affected.is_empty() => vec![context.controller],
        None => affected.to_vec(),
    };
    let spell = context
        .event
        .arg(events::AbilityContext::SPELL_OR_ABILITY)
        .and_then(|value| value.entity())
        .unwrap_or(context.source);
    choosers
        .into_iter()
        .map(|player| {
            rules::EffectOutput::Event(rules::AnyEvent::RequestChoose(events::ChooseRequest {
                player,
                count: wanted,
                cause,
                source: context.source,
                spell,
                filter: filter.clone(),
                purpose: *purpose,
                then: then.map(|follow_up| {
                    Box::new(performer.bind_then_source(follow_up, context.source, None))
                }),
            }))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use vocabulary::card_text;
    use vocabulary::terms;

    use super::perform_choose_effect;

    #[test]
    fn test_usage() {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let player = p1.id;
        let other = p2.id;
        let event = events::Draw {
            drawn: Vec::new(),
            player,
            amount: 1,
            cause: rules::EventId("121.1/draw"),
        };
        game.app.update();
        let amount = |amount: terms::Amount| match amount {
            terms::Amount::Fixed(fixed) => fixed,
            terms::Amount::FromArg(_)
            | terms::Amount::Characteristic(_)
            | terms::Amount::TappedCreaturePower
            | terms::Amount::Count(_)
            | terms::Amount::Minus(..)
            | terms::Amount::Times(..)
            | terms::Amount::PaidAdditionalCost { .. }
            | terms::Amount::Counters { .. }
            | terms::Amount::ColorsOfManaSpent
            | terms::Amount::HappenedCount { .. }
            | terms::Amount::ChosenAsEntersCount
            | terms::Amount::ChosenVariable(_)
            | terms::Amount::PhyrexianLifePaid
            | terms::Amount::LifeLostByPreviousEffect
            | terms::Amount::EnteringCounters(_) => 0,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let context = rules::EffectContext::for_event(&event, &answers, &[], &[]);
                let kind = terms::EffectKind::Choose {
                    count: terms::Amount::Fixed(1),
                    filter: card_text::permanent(),
                    purpose: events::CHOOSE,
                };
                let outputs = perform_choose_effect(
                    &rules::EffectPerformer,
                    &kind,
                    &context,
                    &[],
                    None,
                    rules::EventId("608.2/resolve"),
                    amount,
                    None,
                );
                assert_eq!(outputs.len(), 1);
                let rules::EffectOutput::Event(rules::AnyEvent::RequestChoose(request)) =
                    &outputs[0]
                else {
                    panic!("expected a choose request");
                };
                assert_eq!(request.player, player);
                assert_eq!(request.count, 1);
                assert_eq!(request.purpose, events::CHOOSE);
                let empty_kind = terms::EffectKind::Choose {
                    count: terms::Amount::Fixed(1),
                    filter: card_text::permanent() & !card_text::permanent(),
                    purpose: events::CHOOSE,
                };
                let outputs = perform_choose_effect(
                    &rules::EffectPerformer,
                    &empty_kind,
                    &context,
                    &[],
                    None,
                    rules::EventId("608.2/resolve"),
                    amount,
                    None,
                );
                assert!(outputs.is_empty());
                let named_event = events::Draw {
                    drawn: Vec::new(),
                    player: other,
                    amount: 1,
                    cause: rules::EventId("121.1/draw"),
                };
                let mut named_context =
                    rules::EffectContext::for_event(&named_event, &answers, &[], &[]);
                named_context.controller = player;
                let named = perform_choose_effect(
                    &rules::EffectPerformer,
                    &kind,
                    &named_context,
                    &[],
                    Some(terms::Subject::One(terms::ArgRef::Entity(*other))),
                    rules::EventId("608.2/resolve"),
                    amount,
                    None,
                );
                assert_eq!(named.len(), 1);
                let rules::EffectOutput::Event(rules::AnyEvent::RequestChoose(named_request)) =
                    &named[0]
                else {
                    panic!("expected a choose request");
                };
                assert_eq!(named_request.player, other);
            })
            .unwrap();
    }
}

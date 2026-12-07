use vocabulary::logic;
use vocabulary::logic::event::Event;
use vocabulary::terms;

use crate::counters;
use crate::events;
use crate::rules;
use crate::zones;

pub fn resolve_amount<E: Event>(
    _performer: &rules::EffectPerformer,
    amount: &terms::Amount,
    context: &rules::EffectContext<'_, E>,
) -> u32 {
    fn recursion<E: Event>(amount: &terms::Amount, context: &rules::EffectContext<'_, E>) -> u32 {
        match amount {
            terms::Amount::Fixed(fixed) => *fixed,
            terms::Amount::FromArg(id) => match context.event.arg(*id) {
                Some(logic::ArgValue::Amount(found)) => found,
                _ => 0,
            },
            terms::Amount::Characteristic(found) => {
                context.answers.characteristic_amount(*found, context.event, context.source)
            }
            terms::Amount::Counters { kind, of } => {
                let reference = *of;
                let entity = context
                    .answers
                    .resolve(reference, context.event)
                    .or_else(|| {
                        (reference
                            == terms::ArgRef::SourceOf(events::AbilityContext::SPELL_OR_ABILITY))
                        .then_some(logic::ArgValue::Entity(context.source))
                    })
                    .and_then(|value| match value {
                        logic::ArgValue::Entity(entity) => Some(entity),
                        logic::ArgValue::Player(player) => Some(*player),
                        logic::ArgValue::Entities(entities) => entities.first().copied(),
                        logic::ArgValue::Amount(_)
                        | logic::ArgValue::Event(_)
                        | logic::ArgValue::Counter(_) => None,
                    });
                let found = entity.and_then(|entity| context.answers.entities.get(entity).ok());
                let last_known = found
                    .and_then(|found| found.get::<zones::LastKnown>())
                    .map(|last_known| last_known.counters.get(*kind));
                let live = found
                    .and_then(|found| found.get::<counters::Counters>())
                    .map(|held| held.get(*kind));
                bevy::log::trace!(
                    target: "verdigris::608.2h",
                    ?reference,
                    ?kind,
                    ?last_known,
                    ?live,
                    "counter amount read"
                );
                last_known.or(live).unwrap_or_default()
            }
            terms::Amount::Count(filter) => context
                .answers
                .entities
                .iter()
                .filter(|entity| context.answers.eval(filter, context.event, Some(entity.id())))
                .count()
                .try_into()
                .unwrap_or_default(),
            terms::Amount::Minus(inner, subtract) => {
                recursion(inner, context).saturating_sub(*subtract)
            }
            terms::Amount::Times(factor, inner) => recursion(inner, context)
                .saturating_mul(u32::try_from(**factor).unwrap_or_default()),
        }
    }

    recursion(amount, context)
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::events;
    use crate::rules;
    use crate::rules::EffectContext;
    use crate::testing::*;
    use vocabulary::terms;

    use super::resolve_amount;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _]) = MockGame::new([P1, P2]);
        let player = p1.id;
        let event = events::Draw {
            player,
            amount: 1,
            cause: rules::EventId("121.1/draw"),
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let context = EffectContext::for_event(&event, &answers, &[], &[]);
                let performer = rules::EffectPerformer;
                assert_eq!(
                    resolve_amount(&performer, &terms::Amount::Fixed(3), &context),
                    3
                );
                assert_eq!(
                    resolve_amount(
                        &performer,
                        &terms::Amount::Minus(Box::new(terms::Amount::Fixed(1)), 3),
                        &context
                    ),
                    0
                );
                assert_eq!(
                    resolve_amount(
                        &performer,
                        &terms::Amount::Times(
                            terms::KeywordAmount(2),
                            Box::new(terms::Amount::Fixed(3)),
                        ),
                        &context
                    ),
                    6
                );
            })
            .unwrap();
    }
}

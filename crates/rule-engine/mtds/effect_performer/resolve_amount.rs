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
            terms::Amount::SignedFixed(fixed) => u32::try_from(*fixed).unwrap_or_default(),
            terms::Amount::FromArg(id) => {
                match context.answers.resolve_trigger_arg(*id, context.event) {
                    Some(logic::ArgValue::Amount(found)) => found,
                    _ => 0,
                }
            }
            terms::Amount::Characteristic(found) => {
                let created_or_chosen = match found.subject {
                    terms::Subject::One(terms::ArgRef::Created) => context.created.first().copied(),
                    terms::Subject::One(terms::ArgRef::Chosen) => context.chosen_target,
                    _ => None,
                };
                let found = created_or_chosen.map_or(*found, |entity| terms::CharacteristicOf {
                    characteristic: found.characteristic,
                    subject: terms::Subject::One(terms::ArgRef::Entity(entity)),
                });
                context.answers.characteristic_amount(found, context.event, context.source)
            }
            terms::Amount::TappedCreaturePower => {
                rules::EffectPerformer.tapped_creature_power(context)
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
                        logic::ArgValue::ObjectOrPlayer(found) => Some(found.entity()),
                        logic::ArgValue::Player(player) => Some(*player),
                        logic::ArgValue::Entities(entities) => entities.first().copied(),
                        logic::ArgValue::Amount(_)
                        | logic::ArgValue::Event(_)
                        | logic::ArgValue::Counter(_) => None,
                    });
                let found = entity.and_then(|entity| context.answers.entities.get(entity).ok());
                let left_zone = found.is_some_and(|found| found.get::<zones::LeftZone>().is_some());
                let last_known = left_zone
                    .then(|| found.and_then(|found| found.get::<zones::LastKnown>()))
                    .flatten()
                    .map(|last_known| last_known.counters.get(*kind));
                let live = found
                    .and_then(|found| found.get::<counters::Counters>())
                    .map(|held| held.get(*kind));
                let amount = if left_zone { last_known.or(live) } else { live };
                bevy::log::trace!(
                    target: "verdigris::608.2h",
                    ?reference,
                    ?kind,
                    left_zone,
                    ?last_known,
                    ?live,
                    ?amount,
                    "counter amount read"
                );
                amount.unwrap_or_default()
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
                recursion(inner, context).saturating_sub(recursion(subtract, context))
            }
            terms::Amount::Times(factor, inner) => recursion(inner, context)
                .saturating_mul(u32::try_from(**factor).unwrap_or_default()),
            terms::Amount::HappenedCount {
                pattern,
                window,
                before,
            } => rules::EffectPerformer.happened_count_amount(context, pattern, *window, *before),
            terms::Amount::LifeLostByPreviousEffect => context.life_lost_by_previous_effect,
            terms::Amount::PaidAdditionalCost { id, instance, of } => {
                rules::EffectPerformer.paid_additional_count(context, *id, *instance, *of)
            }
            terms::Amount::EnteringChoiceCount { id, instance, of } => {
                rules::EffectPerformer.entering_choice_amount(context, *id, *instance, *of)
            }
            terms::Amount::ColorsOfManaSpent
            | terms::Amount::ChosenAsEntersCount
            | terms::Amount::PhyrexianLifePaid
            | terms::Amount::EnteringCounters(_)
            | terms::Amount::ChosenVariable(_) => 0,
        }
    }

    recursion(amount, context)
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::PLAYER;
    use crate::counters;
    use crate::events;
    use crate::mana;
    use crate::rules;
    use crate::rules::EffectContext;
    use crate::testing::*;
    use crate::zones;
    use vocabulary::card_text;
    use vocabulary::terms;
    use vocabulary::{PLUS_ONE_PLUS_ONE, THIS};

    use super::resolve_amount;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LIGHTNING_BOLT, LIGHTNING_BOLT]).mana_pool(mana![R, R]),
            P2,
        ]);
        let [bolt_1, bolt_2] = game.player(p1).cards_in(HAND).exactly::<2>(LIGHTNING_BOLT)?;
        game.play([p1.cast(bolt_1).targeting(p2), p1.cast(bolt_2).targeting(p2)])?;
        let [first_cast, second_cast] = game.stack().exactly::<2>(LIGHTNING_BOLT)?;
        let (first_cast, second_cast) = (*first_cast, *second_cast);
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
                let context = EffectContext::for_event(&event, &answers, &[], &[]);
                let performer = rules::EffectPerformer;
                assert_eq!(
                    resolve_amount(&performer, &terms::Amount::Fixed(3), &context),
                    3
                );
                let casts_this_turn: terms::Amount =
                    card_text::happened(PLAYER.cast(card_text::spell()))
                        .within(terms::THIS_TURN)
                        .count()
                        .into();
                assert_eq!(resolve_amount(&performer, &casts_this_turn, &context), 2);
                let storm: terms::Amount = card_text::happened(PLAYER.cast(card_text::spell()))
                    .within(terms::THIS_TURN)
                    .before(THIS)
                    .count()
                    .into();
                for (spell, expected) in [(first_cast, 0), (second_cast, 1)] {
                    let event = events::AbilityContext {
                        spell_or_ability: spell,
                    };
                    let context = EffectContext::for_event(&event, &answers, &[], &[]);
                    assert_eq!(resolve_amount(&performer, &storm, &context), expected);
                }
                assert_eq!(
                    resolve_amount(
                        &performer,
                        &terms::Amount::Minus(
                            Box::new(terms::Amount::Fixed(1)),
                            Box::new(terms::Amount::Fixed(3)),
                        ),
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
        Ok(())
    }

    #[test]
    fn counters_amount_reads_current_counters_while_on_the_battlefield() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([NESSIAN_ASP]).mana_pool(mana![12, G, G]), P2]);
        let [asp] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(NESSIAN_ASP)?;
        game.play([p1.activate_ability(asp.activated_ability())])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let mut expected = counters::Counters::default();
        expected.add(PLUS_ONE_PLUS_ONE, 4);
        assert_eq!(game.get::<counters::Counters>(asp), Some(expected));

        let asp = *asp;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let found = answers.entities.get(asp).expect("the asp exists");
                assert!(found.get::<zones::LeftZone>().is_none());
                assert!(found.get::<zones::LastKnown>().is_none());
                let event = events::AbilityContext {
                    spell_or_ability: asp,
                };
                let context = EffectContext::for_event(&event, &answers, &[], &[]);
                assert_eq!(
                    resolve_amount(
                        &rules::EffectPerformer,
                        &terms::Amount::from(card_text::counters(PLUS_ONE_PLUS_ONE).of(THIS)),
                        &context,
                    ),
                    4
                );
            })
            .unwrap();
        Ok(())
    }
}

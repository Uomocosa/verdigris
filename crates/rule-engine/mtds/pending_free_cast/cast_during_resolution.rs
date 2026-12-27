use bevy::prelude::{Commands, MessageWriter};

use crate::TARGET;
use crate::actions;
use crate::cards;
use crate::datalog;
use crate::effects;
use crate::events;
use crate::rules;
use crate::stack;
use crate::zones;

pub fn cast_during_resolution(
    pending: &stack::PendingFreeCast,
    commands: &mut Commands,
    asks: &mut MessageWriter<actions::Ask>,
    failures: &mut datalog::TranslationFailures,
    answers: &datalog::Answers,
    cast: &stack::FreeCast,
) -> bool {
    let paid_alternative = (cast.alternative.id, cast.alternative.instance);
    let target = cast
        .definition
        .spell_ability()
        .and_then(|effect| effect.target.clone())
        .or_else(|| cast.alternative.target.as_deref().cloned())
        .or_else(|| cast.definition.enchant().map(|filter| effects::target(1, filter)))
        .filter(|target| {
            answers.rules.target_required(
                target,
                cast.card,
                pending.player,
                stack::PaidAlternative::Settled(Some(paid_alternative)),
                stack::PaidAdditional::Settled(&[]),
            )
        });
    let choice = target.as_ref().map(|target| actions::PickChoice {
        id: TARGET,
        player: pending.player,
        source: Some(cast.card),
        among: actions::Candidates::Matching {
            filter: target.filter.clone() & !effects::Filter::source(),
            context: events::AbilityContext {
                spell_or_ability: cast.card,
            },
            check: actions::CandidateCheck::BecomeTarget,
        },
        count: actions::Count::from_range(target.min, target.count),
        ordered: false,
    });
    if let Some(choice) = &choice {
        let has_legal = match datalog::Solver::pick_candidates(answers, choice, pending.player) {
            Ok(listed) => listed.iter().any(|(_, legality)| *legality == rules::Legality::Legal),
            Err(error) => {
                failures.push(error);
                false
            }
        };
        if !has_legal && target.as_ref().is_some_and(|target| target.min > 0) {
            bevy::log::debug!(
                target: "verdigris::601.2c",
                card = ?cast.card,
                caster = ?pending.player,
                "702.85a/702.60a: spell has no legal target, so it is not cast"
            );
            return false;
        }
    }
    let moved = zones::move_object(
        commands,
        cast.card,
        cast.definition.clone(),
        cast.owner,
        cast.has_token.then_some(cards::Token),
        cast.stack_zone,
    );
    commands.entity(moved).insert((
        cards::Controller(pending.player),
        stack::CastFromZone(cast.from_zone),
        stack::CastWithAlternativeCost(cast.alternative.clone()),
    ));
    if answers
        .rules
        .entities
        .get(cast.card)
        .is_ok_and(|entity| entity.get::<stack::CardCopy>().is_some())
    {
        commands.entity(moved).insert(stack::CardCopy);
    }
    if let Some(outcome) = &cast.outcome {
        commands.entity(moved).insert(outcome.clone());
    }
    bevy::log::debug!(
        target: "verdigris::118.9",
        card = ?cast.card,
        ?moved,
        caster = ?pending.player,
        from = ?cast.from,
        alternative_id = ?cast.alternative.id,
        "cast during resolution for an alternative cost"
    );
    if pending.offer_additional_costs(
        commands,
        asks,
        moved,
        cast.definition.additional_cast_costs(),
    ) {
        return true;
    }
    if let Some(mut choice) = choice {
        choice.source = Some(moved);
        if let actions::Candidates::Matching { context, .. } = &mut choice.among {
            context.spell_or_ability = moved;
        }
        asks.write(actions::Ask(actions::Choice::Pick(choice)));
        commands.entity(moved).insert(stack::CastingStage::AwaitingTargets);
    } else {
        stack::PendingFreeCast::insert_unpaid_cost(commands, moved, &cast.alternative);
    }
    true
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::{Commands, Entity, MessageWriter, Query, ResMut};

    use crate::HAND;
    use crate::STACK;
    use crate::actions;
    use crate::cards;
    use crate::cost;
    use crate::datalog;
    use crate::rules;
    use crate::stack;
    use crate::testing::*;
    use crate::zones;
    use vocabulary::terms;

    use super::cast_during_resolution;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.hand([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let card = Entity::from(bears);
        game.app
            .world_mut()
            .run_system_once(
                move |mut commands: Commands,
                      mut asks: MessageWriter<actions::Ask>,
                      mut failures: ResMut<datalog::TranslationFailures>,
                      answers: datalog::Answers,
                      lookup: zones::ZoneLookup,
                      query: Query<(&cards::CardDefinition, &cards::Owner)>| {
                    let stack_zone = lookup.find(STACK, None).unwrap();
                    let (definition, owner) = query.get(card).unwrap();
                    let alternative = terms::ActionCost::mana_only(
                        terms::KeywordId("702.35a/madness"),
                        cost![R],
                        terms::ZoneName::Hand,
                    );
                    let pending = stack::PendingFreeCast {
                        player: p1.id,
                        cause: rules::EventId("702.85/cascade"),
                        source: card,
                        cards: Vec::new(),
                        found: None,
                        amount: 0,
                        cost: Some(alternative.clone()),
                    };
                    let cast = stack::FreeCast {
                        card,
                        definition: definition.clone(),
                        owner: *owner,
                        has_token: false,
                        stack_zone,
                        from_zone: stack_zone,
                        from: terms::ZoneName::Hand,
                        alternative,
                        outcome: Some(stack::CastDuringResolutionOutcome {
                            card,
                            player: p1.id,
                            cause: rules::EventId("702.35a/madness"),
                            source: card,
                            cost: pending.cost.clone(),
                        }),
                    };
                    assert!(
                        cast_during_resolution(
                            &pending,
                            &mut commands,
                            &mut asks,
                            &mut failures,
                            &answers,
                            &cast
                        ),
                        "a spell with no target is cast"
                    );
                },
            )
            .unwrap();
        assert!(game.stack().has(GRIZZLY_BEARS));
        let [on_stack] = game.stack().exactly::<1>(GRIZZLY_BEARS)?;
        assert_eq!(
            game.get::<stack::CastWithAlternativeCost>(on_stack)
                .map(|alternative| alternative.pay.mana),
            Some(cost![R]),
            "118.9: the marker carries the alternative cost to pay"
        );
        assert_eq!(
            game.get::<stack::UnpaidCost>(on_stack).map(|unpaid| unpaid.mana),
            Some(cost![R]),
            "601.2f: the locked-in base is the alternative mana cost"
        );
        assert!(
            game.get::<stack::CastDuringResolutionOutcome>(on_stack).is_some(),
            "608.2g: the outcome marker waits on the stack spell"
        );

        Ok(())
    }

    #[test]
    fn alternative_cost_parts_are_recorded_unpaid_without_a_casting_stage() -> TestResult {
        let (mut game, [p1, _]) =
            MockGame::new([P1.hand([GRIZZLY_BEARS]).graveyard([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let card = Entity::from(bears);
        game.app
            .world_mut()
            .run_system_once(
                move |mut commands: Commands,
                      mut asks: MessageWriter<actions::Ask>,
                      mut failures: ResMut<datalog::TranslationFailures>,
                      answers: datalog::Answers,
                      lookup: zones::ZoneLookup,
                      query: Query<(&cards::CardDefinition, &cards::Owner)>| {
                    let stack_zone = lookup.find(STACK, None).unwrap();
                    let (definition, owner) = query.get(card).unwrap();
                    let pending = stack::PendingFreeCast {
                        player: p1.id,
                        cause: rules::EventId("702.85/cascade"),
                        source: card,
                        cards: Vec::new(),
                        found: None,
                        amount: 0,
                        cost: None,
                    };
                    let cast = stack::FreeCast {
                        card,
                        definition: definition.clone(),
                        owner: *owner,
                        has_token: false,
                        stack_zone,
                        from_zone: stack_zone,
                        from: terms::ZoneName::Hand,
                        alternative: terms::ActionCost {
                            form: terms::CastFormKind::Alternative,
                            id: terms::KeywordId("702.35a/madness"),
                            instance: 0,
                            pay: vocabulary::logic::Cost {
                                mana: cost![R],
                                parts: vec![terms::CostPart::exile_from_graveyard(1)],
                            },
                            condition: None,
                            from: Some(terms::ZoneName::Hand),
                            listed: None,
                            turn_up_cost: None,
                            target: None,
                            to_graveyard_if_not_cast: false,

                            rather_than: Some(terms::MANA_COST),
                            when: terms::AdditionalCostWhen::Announced,
                            repeatable: false,
                        },
                        outcome: None,
                    };
                    assert!(
                        cast_during_resolution(
                            &pending,
                            &mut commands,
                            &mut asks,
                            &mut failures,
                            &answers,
                            &cast
                        ),
                        "a spell with a cost part and no target is cast"
                    );
                },
            )
            .unwrap();
        let [on_stack] = game.stack().exactly::<1>(GRIZZLY_BEARS)?;
        assert_eq!(
            game.get::<stack::UnpaidCost>(on_stack).map(|unpaid| unpaid.mana),
            Some(cost![R]),
            "601.2f: the alternative mana is the base even with parts"
        );
        assert_eq!(
            game.get::<stack::UnpaidCastCostParts>(on_stack).map(|parts| parts.parts.len()),
            Some(1),
            "601.2e: the part is recorded unpaid with nothing chosen yet"
        );
        assert_eq!(
            game.get::<stack::CastingStage>(on_stack),
            None,
            "601.2e: no stage waits while the part is checked"
        );
        Ok(())
    }
}

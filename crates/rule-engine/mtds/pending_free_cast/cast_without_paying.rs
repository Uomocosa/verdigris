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
use vocabulary::terms;

pub fn cast_without_paying(
    pending: &stack::PendingFreeCast,
    commands: &mut Commands,
    asks: &mut MessageWriter<actions::Ask>,
    failures: &mut datalog::TranslationFailures,
    answers: &datalog::Answers,
    cast: &stack::FreeCast,
) -> bool {
    let target = cast
        .definition
        .spell_ability()
        .and_then(|effect| effect.target.clone())
        .or_else(|| cast.definition.enchant().map(|filter| effects::target(1, filter)))
        .filter(|target| {
            answers.rules.target_required(
                target,
                cast.card,
                pending.player,
                stack::PaidAlternative::Settled(Some(cast.alternative_id)),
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
        count: actions::Count::exactly(target.count),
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
        if !has_legal {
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
        stack::CastWithAlternativeCost(terms::AlternativeCost {
            id: cast.alternative_id,
            mana: cards::Cost::default(),
            parts: Vec::new(),
            condition: None,
            from: cast.from,
        }),
    ));
    bevy::log::debug!(
        target: "verdigris::118.9",
        card = ?cast.card,
        ?moved,
        caster = ?pending.player,
        from = ?cast.from,
        "cast without paying its mana cost"
    );
    match choice {
        Some(mut choice) => {
            choice.source = Some(moved);
            if let actions::Candidates::Matching { context, .. } = &mut choice.among {
                context.spell_or_ability = moved;
            }
            asks.write(actions::Ask(actions::Choice::Pick(choice)));
            commands.entity(moved).insert(stack::CastingStage::AwaitingTargets);
        }
        None => {
            commands.entity(moved).insert((
                stack::CastingStage::AwaitingPayment,
                stack::UnpaidCost {
                    mana: cards::Cost::default(),
                    permanent: None,
                    self_cost: None,
                    tap_others: None,
                },
            ));
        }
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
    use crate::datalog;
    use crate::rules;
    use crate::stack;
    use crate::testing::*;
    use crate::zones;
    use vocabulary::terms;

    use super::cast_without_paying;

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
                    let pending = stack::PendingFreeCast {
                        player: p1.id,
                        cause: rules::EventId("702.85/cascade"),
                        source: card,
                        cards: Vec::new(),
                        found: None,
                        ripple: false,
                        amount: 0,
                    };
                    let cast = stack::FreeCast {
                        card,
                        definition: definition.clone(),
                        owner: *owner,
                        has_token: false,
                        stack_zone,
                        from_zone: stack_zone,
                        from: terms::ZoneName::Hand,
                        alternative_id: terms::KeywordId("702.85a/cascade"),
                    };
                    assert!(
                        cast_without_paying(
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
        Ok(())
    }
}

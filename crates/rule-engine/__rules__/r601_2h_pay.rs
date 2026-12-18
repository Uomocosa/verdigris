use crate::EXILE;
use crate::HAND;
use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, Entity, Has, MessageReader, MessageWriter, Query, With, Without};

use crate::Attempt;
use crate::Did;
use crate::abilities;
use crate::actions;
use crate::cards;
use crate::events;
use crate::players;
use crate::rules;
use crate::stack;
use crate::zones;
use vocabulary::terms;

const CAUSE: rules::EventId = rules::EventId("601.2h/pay");

const PAY_COST_CARDS: actions::ChoiceId = actions::ChoiceId("601.2h");

type AskedSpell<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static cards::CardDefinition,
        &'static cards::Controller,
        &'static cards::Owner,
        &'static zones::InZone,
        Has<cards::Token>,
    ),
>;

fn take_the_chosen_cost_cards(
    mut answers: MessageReader<actions::Answered>,
    mut commands: Commands,
    cards: AskedSpell<'_, '_>,
    extras: Query<(
        Option<&stack::UnpaidCastCostParts>,
        Option<&stack::CastWithAlternativeCost>,
    )>,
) {
    for answered in answers.read() {
        let actions::Choice::Pick(choice) = &answered.choice else {
            continue;
        };
        if choice.id != PAY_COST_CARDS {
            continue;
        }
        let actions::Action::Choose(chosen_cards) = &answered.answer else {
            continue;
        };
        let Some(spell) = choice.source else {
            continue;
        };
        let Ok((Some(unpaid_parts), alternative)) = extras.get(spell) else {
            continue;
        };
        let parts = unpaid_parts.parts.clone();
        let mut chosen = unpaid_parts.chosen.clone();
        chosen.extend(chosen_cards.iter().copied());
        let mut remaining = chosen.len();
        let mut next_part = None;
        for part in &parts {
            let count = usize::try_from(part.count()).unwrap_or(usize::MAX);
            if remaining >= count {
                remaining = remaining.saturating_sub(count);
            } else {
                next_part = Some(part.clone());
                break;
            }
        }
        commands.entity(spell).insert(stack::UnpaidCastCostParts { parts, chosen });
        if next_part.is_some() {
            commands.entity(spell).remove::<stack::CastingStage>();
            continue;
        }
        let Ok((_, definition, _, _, _, _)) = cards.get(spell) else {
            continue;
        };
        let mana = alternative.map_or(definition.cost, |alternative| alternative.mana);
        commands.entity(spell).insert((
            stack::CastingStage::AwaitingPayment,
            stack::UnpaidCost {
                mana,
                permanent: None,
                self_cost: None,
            },
        ));
    }
}

type UntappedPermanents<'w, 's, 'controller, 'definition> = Query<
    'w,
    's,
    (
        &'controller cards::Controller,
        &'definition cards::CardDefinition,
    ),
    (With<cards::OnBattlefield>, Without<cards::Tapped>),
>;

type PayingObject<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static stack::UnpaidCost,
        &'static cards::Controller,
        Option<&'static cards::Owner>,
        Option<&'static cards::CardDefinition>,
        Option<&'static stack::AbilityOnStack>,
        Option<&'static stack::CastFromZone>,
        Option<&'static stack::UnpaidCastCostParts>,
        Has<cards::Token>,
    ),
>;

/// 601.2h The player pays the total cost. First, they pay all costs that don’t involve random
/// elements or moving objects from the library to a public zone, in any order. Then they pay all
/// remaining costs in any order. Partial payments are not allowed. Unpayable costs can’t be paid.
///
/// # Notes
///
/// A spell's non-mana cast-cost parts (escape's "Exile eight other cards", 702.138a) are taken
/// here from the caster's answers (`UnpaidCastCostParts`, asked at 601.2e) and paid here too:
/// exile parts move to exile (701.13a), discard parts
/// are announced as one `Discard` (701.9a). Known difference: a mana ability activated at
/// 601.2g pays the mana straight from the pool (`r601_2g_mana_abilities`) and clears the
/// `UnpaidCost` before this rule runs, so those chosen cards would not move; casting with a
/// non-mana part from a mana pool follows the CR, casting by tapping for mana is not [yet].
///
/// An activated ability's self cost is paid here: discarding the source card is announced as a
/// `Discard` event, so the card reaches its owner's graveyard before the ability resolves. Exiling
/// the source card (702.97a scavenge) is announced as a `MoveToZone` move to the exile zone
/// (701.13a), so the card leaves last known information for the resolving ability (608.2h, 113.7a).
///
/// 701.20a If the cost to activate an ability includes revealing a card, the card remains revealed
/// from the time the ability is announced until the time it leaves the stack. 701.20b Revealing a
/// card doesn't cause it to leave the zone it's in. There is no hidden information to update yet,
/// so this payment only logs; 702.57b's "plays with that card revealed" is not modelled.
///
/// A successful payment is when an activated ability has been activated (602.2), so `Did<Activate>`
/// is written here, not when 602.2a announced it: a later counter does not undo the activation
/// (602.5b), but an activation whose costs can't be paid never happened (601.2h, 602.2). Mana
/// abilities are paid by 605.3a instead and leave no row, so 702.177b's "begun to activate" is not
/// modelled: "An effect may allow you to take an action as long as you haven’t activated an exhaust
/// ability this turn. Such an effect allows that action only if you haven’t begun to activate an
/// exhaust ability this turn." No card here asks that question yet.
pub fn r601_2h_pay() -> ScheduleConfigs<ScheduleSystem> {
    (take_the_chosen_cost_cards, pay_the_total_cost).chain()
}

fn pay_the_total_cost(
    mut rejected: MessageWriter<actions::Rejected>,
    mut announcer: stack::CostAnnouncer,
    mut did_activations: MessageWriter<Did<events::Activate>>,
    mut commands: Commands,
    cards: PayingObject<'_, '_>,
    mut pools: Query<&mut cards::ManaPool>,
    untapped_permanents: UntappedPermanents<'_, '_, '_, '_>,
    in_zones: Query<&zones::InZone>,
    zones: zones::ZoneLookup,
) {
    for (
        object,
        unpaid,
        controller,
        owner,
        definition,
        ability,
        cast_from,
        paid_parts,
        has_token,
    ) in cards.iter()
    {
        let Ok(mut pool) = pools.get_mut(***controller) else {
            continue;
        };
        if pool.pay(unpaid.mana) {
            commands.entity(object).remove::<stack::UnpaidCost>().remove::<stack::CastingStage>();
            if let Some(ability) = ability {
                pay_self_cost(
                    ability,
                    unpaid,
                    **controller,
                    &in_zones,
                    &zones,
                    &mut announcer,
                );
            } else if let Some(paid_parts) = paid_parts {
                pay_cast_cost_parts(
                    &mut commands,
                    object,
                    paid_parts,
                    &in_zones,
                    &zones,
                    &mut announcer,
                );
            }
            if let Some(activation) = ability.and_then(|ability| ability.activation) {
                did_activations.write(Did(activation));
            }
            continue;
        }
        let does_controller_have_an_untapped_permanent_with_a_mana_ability =
            untapped_permanents.iter().any(|(permanent_controller, permanent)| {
                **permanent_controller == **controller && permanent.has_mana_ability()
            });
        if does_controller_have_an_untapped_permanent_with_a_mana_ability {
            continue;
        }
        if let Some(ability) = ability {
            commands.entity(object).despawn();
            if unpaid.permanent == Some(abilities::PermanentActivation::Untap) {
                commands.entity(ability.source).insert(cards::Tapped);
            }
            if unpaid.permanent == Some(abilities::PermanentActivation::Tap) {
                commands.entity(ability.source).remove::<cards::Tapped>();
            }
            rejected.write(actions::Rejected::CannotActivateAbility {
                permanent: ability.source,
            });
        } else if let (Some(owner), Some(definition)) = (owner, definition) {
            let destination = cast_from.map(|cast_from_zone| **cast_from_zone).or_else(|| {
                bevy::log::warn!(
                    target: "verdigris::732.1",
                    ?object,
                    "missing CastFromZone on illegally cast spell; falling back to hand"
                );
                zones.find(HAND, Some(**owner))
            });
            if let Some(destination) = destination {
                let moved = zones::move_object(
                    &mut commands,
                    object,
                    definition.clone(),
                    *owner,
                    has_token.then_some(cards::Token),
                    destination,
                );
                rejected.write(actions::Rejected::CannotPay { spell: moved });
            } else {
                rejected.write(actions::Rejected::CannotPay { spell: object });
            }
        } else {
            rejected.write(actions::Rejected::CannotPay { spell: object });
        }
    }
}

fn pay_self_cost(
    ability: &stack::AbilityOnStack,
    unpaid: &stack::UnpaidCost,
    player: players::PlayerId,
    in_zones: &Query<&zones::InZone>,
    zones: &zones::ZoneLookup,
    announcer: &mut stack::CostAnnouncer,
) {
    match unpaid.self_cost {
        Some(abilities::SelfCost::Discard) => {
            announcer.discards.write(Attempt(events::Discard {
                cards: vec![ability.source],
                cause: CAUSE,
            }));
        }
        Some(abilities::SelfCost::Exile) => {
            if let (Ok(in_zone), Some(exile)) =
                (in_zones.get(ability.source), zones.find(EXILE, None))
            {
                announcer.zone_moves.write(Attempt(events::MoveToZone {
                    object: ability.source,
                    from: Some(**in_zone),
                    to: exile,
                    cause: CAUSE,
                    counters: Vec::new(),
                    is_entering_tapped: false,
                    then: None,
                }));
            }
        }
        Some(abilities::SelfCost::Sacrifice) => {
            announcer.sacrifices.write(Attempt(events::Sacrifice {
                permanent: ability.source,
                cause: CAUSE,
                player,
                source: ability.source,
            }));
        }
        Some(abilities::SelfCost::Reveal) => {
            bevy::log::debug!(target: "verdigris::701.20a", source = ?ability.source, "revealed as a cost");
        }
        None => {}
    }
}

fn pay_cast_cost_parts(
    commands: &mut Commands,
    object: Entity,
    paid_parts: &stack::UnpaidCastCostParts,
    in_zones: &Query<&zones::InZone>,
    zones: &zones::ZoneLookup,
    announcer: &mut stack::CostAnnouncer,
) {
    commands.entity(object).remove::<stack::UnpaidCastCostParts>();
    let mut chosen = paid_parts.chosen.iter();
    for part in &paid_parts.parts {
        let count = usize::try_from(part.count()).unwrap_or(usize::MAX);
        let part_cards: Vec<Entity> = chosen.by_ref().take(count).copied().collect();
        match part {
            terms::CastCostPart::Exile { .. } => {
                if let Some(exile) = zones.find(EXILE, None) {
                    for card in part_cards {
                        if let Ok(in_zone) = in_zones.get(card) {
                            announcer.zone_moves.write(Attempt(events::MoveToZone {
                                object: card,
                                from: Some(**in_zone),
                                to: exile,
                                cause: CAUSE,
                                counters: Vec::new(),
                                is_entering_tapped: false,
                                then: None,
                            }));
                        }
                    }
                }
            }
            terms::CastCostPart::Discard { .. } => {
                if !part_cards.is_empty() {
                    announcer.discards.write(Attempt(events::Discard {
                        cards: part_cards,
                        cause: CAUSE,
                    }));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::actions;
    use crate::cards;
    use crate::counters;
    use crate::mana;
    use crate::stack;
    use crate::testing::*;
    use crate::{BATTLEFIELD, EXILE, GRAVEYARD, PLUS_ONE_PLUS_ONE};
    use vocabulary::terms;

    #[test]
    fn pays_the_cost_and_casts_the_spell() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]), P2]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p1.cast(bolt).targeting(p2)])?;
        assert!(game.last_rejection().is_none());
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        Ok(())
    }

    #[test]
    fn cannot_cast_without_mana() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.hand([LIGHTNING_BOLT]), P2]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let err = game.play([p1.cast(bolt).targeting(p2)]).unwrap_err();
        let [bolt_back] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotPay {
                spell: bolt_back.into()
            })
        );
        assert!(game.moved(bolt).to(HAND).of(p1));
        Ok(())
    }

    #[test]
    fn casting_ox_of_agonas_with_escape_exiles_eight_chosen_cards_and_enters_with_a_counter()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([FOREST])
                .graveyard([
                    OX_OF_AGONAS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                ])
                .mana_pool(mana![R, R]),
            P2,
        ]);
        let [ox] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(OX_OF_AGONAS)?;
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        let bears = game.player(p1).cards_in(GRAVEYARD).exactly::<8>(GRIZZLY_BEARS)?;

        game.play([p1.cast(ox)])?;
        game.play([p1.exile(bears)])?;
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        game.player(p1).cards_in(EXILE).exactly::<8>(GRIZZLY_BEARS)?;
        game.player(p1).cards_in(GRAVEYARD).exactly::<0>(GRIZZLY_BEARS)?;
        let [on_stack] = game.stack().exactly::<1>(OX_OF_AGONAS)?;
        let alternative = game
            .app
            .world()
            .get::<stack::CastWithAlternativeCost>(*on_stack)
            .cloned()
            .expect("escaped cast should be marked with its alternative cost");
        assert_eq!(alternative.id, terms::KeywordId("702.138a/escape"));

        game.play([p1.arrange_graveyard(bears)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(OX_OF_AGONAS)?;
        let mut expected = counters::Counters::default();
        expected.add(PLUS_ONE_PLUS_ONE, 1);
        assert_eq!(game.get::<counters::Counters>(entered), Some(expected));
        assert_eq!(game.pt(entered), Some(crate::pt!(5, 3)));

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.discard([forest])])?;
        game.player(p1).cards_in(HAND).exactly::<3>(GRIZZLY_BEARS)?;
        Ok(())
    }

    #[test]
    fn casting_ox_of_agonas_without_escape_enters_without_a_counter() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([OX_OF_AGONAS]).mana_pool(mana![3, R, R]), P2]);
        let [ox] = game.player(p1).cards_in(HAND).exactly::<1>(OX_OF_AGONAS)?;
        game.play([p1.cast(ox).pass_priority(), p2.pass_priority()])?;
        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(OX_OF_AGONAS)?;
        assert_eq!(game.get::<counters::Counters>(entered), None);
        assert_eq!(game.pt(entered), Some(crate::pt!(4, 2)));
        Ok(())
    }

    #[test]
    fn casting_radical_idea_with_jump_start_discards_a_card_draws_and_exiles_it() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([FOREST]).graveyard([RADICAL_IDEA]).mana_pool(mana![1, U]),
            P2,
        ]);
        let [radical_idea] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(RADICAL_IDEA)?;
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        game.play([p1.cast(radical_idea)])?;
        game.play([p1.discard([forest])])?;
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        assert!(game.moved(forest).to(GRAVEYARD).of(p1));
        let [on_stack] = game.stack().exactly::<1>(RADICAL_IDEA)?;
        let alternative = game
            .app
            .world()
            .get::<stack::CastWithAlternativeCost>(*on_stack)
            .cloned()
            .expect("jump-start cast should be marked with its alternative cost");
        assert_eq!(alternative.id, terms::KeywordId("702.133a/jump-start"));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let [_drawn] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        assert!(game.moved(radical_idea).to(EXILE).of(p1));
        assert!(!game.card(radical_idea).is_in(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn casting_radical_idea_from_hand_puts_it_into_graveyard() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([RADICAL_IDEA]).mana_pool(mana![1, U]), P2]);
        let [radical_idea] = game.player(p1).cards_in(HAND).exactly::<1>(RADICAL_IDEA)?;
        game.play([
            p1.cast(radical_idea),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        let [_drawn] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        assert!(game.moved(radical_idea).to(GRAVEYARD).of(p1));
        assert!(!game.card(radical_idea).is_in(EXILE).of(p1));
        Ok(())
    }

    #[test]
    fn casting_ravens_crime_with_retrace_discards_a_land_makes_the_target_discard_and_returns_to_graveyard()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([SWAMP]).hand([FOREST]).graveyard([RAVENS_CRIME]),
            P2.hand([GRIZZLY_BEARS]),
        ]);
        let [swamp] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SWAMP)?;
        let [ravens_crime] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(RAVENS_CRIME)?;
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        let [bears] = game.player(p2).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.activate_ability(swamp.ability())])?;
        game.play([p1.cast(ravens_crime)])?;
        game.play([TestPlayerActions::of(p1).targeting(p2)])?;
        game.play([p1.discard([forest])])?;
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        assert!(game.moved(forest).to(GRAVEYARD).of(p1));
        let [on_stack] = game.stack().exactly::<1>(RAVENS_CRIME)?;
        let alternative = game
            .app
            .world()
            .get::<stack::CastWithAlternativeCost>(*on_stack)
            .cloned()
            .expect("retrace cast should be marked with its alternative cost");
        assert_eq!(alternative.id, terms::KeywordId("702.81a/retrace"));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        assert!(!game.card(bears).is_in(HAND).of(p2));
        assert!(game.moved(ravens_crime).to(GRAVEYARD).of(p1));
        assert!(game.player(p1).cards_in(GRAVEYARD).has(RAVENS_CRIME));
        game.player(p1).cards_in(EXILE).exactly::<0>(RAVENS_CRIME)?;
        Ok(())
    }

    #[test]
    fn casting_skewer_the_critics_for_its_spectacle_cost_after_an_opponent_lost_life() -> TestResult
    {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LIGHTNING_BOLT, SKEWER_THE_CRITICS]).mana_pool(mana![R, R]),
            P2,
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [skewer] = game.player(p1).cards_in(HAND).exactly::<1>(SKEWER_THE_CRITICS)?;
        game.play([
            p1.cast(bolt).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.life(p2), 17);
        game.play([p1.cast(skewer).accept()])?;
        game.tick();
        game.tick();
        assert_eq!(
            game.last_rejection(),
            None,
            "accepting spectacle: {:?}",
            game.last_rejection()
        );
        game.play([
            TestPlayerActions::of(p1).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.life(p2), 14);
        assert_eq!(game.mana_pool(p1), mana![]);
        Ok(())
    }

    #[test]
    fn casting_skewer_the_critics_for_its_mana_cost_when_no_opponent_lost_life() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([SKEWER_THE_CRITICS]).mana_pool(mana![2, R]), P2]);
        let [skewer] = game.player(p1).cards_in(HAND).exactly::<1>(SKEWER_THE_CRITICS)?;
        game.play([
            p1.cast(skewer).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.life(p2), 17);
        assert_eq!(game.mana_pool(p1), mana![]);
        Ok(())
    }

    #[test]
    fn casting_goblin_freerunner_for_its_surge_cost_after_casting_another_spell() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LIGHTNING_BOLT, GOBLIN_FREERUNNER]).mana_pool(mana![R, R, R]),
            P2,
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [freerunner] = game.player(p1).cards_in(HAND).exactly::<1>(GOBLIN_FREERUNNER)?;
        game.play([
            p1.cast(bolt).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.life(p2), 17);
        game.play([p1.cast(freerunner).accept()])?;
        game.tick();
        game.tick();
        assert_eq!(
            game.last_rejection(),
            None,
            "accepting surge: {:?}",
            game.last_rejection()
        );
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GOBLIN_FREERUNNER)?;
        assert_eq!(game.mana_pool(p1), mana![]);
        Ok(())
    }

    #[test]
    fn casting_goblin_freerunner_for_its_mana_cost_when_no_other_spell_was_cast_this_turn()
    -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([GOBLIN_FREERUNNER]).mana_pool(mana![3, R]), P2]);
        let [freerunner] = game.player(p1).cards_in(HAND).exactly::<1>(GOBLIN_FREERUNNER)?;
        game.play([p1.cast(freerunner).pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.last_rejection(), None);
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GOBLIN_FREERUNNER)?;
        assert_eq!(game.mana_pool(p1), mana![]);
        Ok(())
    }
}

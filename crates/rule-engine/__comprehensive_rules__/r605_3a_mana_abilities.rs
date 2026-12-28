use bevy::prelude::{Commands, MessageReader, MessageWriter, ParamSet, Query, Res, ResMut, With};

use crate::abilities;
use crate::actions;
use crate::cards;
use crate::datalog;
use crate::events;
use crate::rules;
use crate::stack;
use crate::turns;

type TappablePermanent<'w, 's> = Query<
    'w,
    's,
    (&'static cards::Controller, Option<&'static cards::Tapped>),
    With<cards::OnBattlefield>,
>;

/// 605.3a A player may activate an activated mana ability whenever they have priority, whenever
/// they are casting a spell or activating an ability that requires a mana payment, or whenever a
/// rule or effect asks for a mana payment, even if it’s in the middle of casting or resolving a
/// spell or activating or resolving an ability.
///
/// # See also
///
/// 107.5. The tap symbol is {T}. The tap symbol in an activation cost means “Tap this permanent.” A
/// permanent that’s already tapped can’t be tapped again to pay the cost. A creature’s activated
/// ability with the tap symbol in its activation cost can’t be activated unless the creature has
/// been under its controller’s control continuously since their most recent turn began. See rule
/// 302.6.
///
/// # Notes
///
/// Assist adds one more chance inside a cast: the player chosen for assist may activate
/// mana abilities while their payment is asked, without priority.
///
/// # Notes
///
/// This rule pays only `{T}` on the source: a mana ability whose cost carries any other
/// part (or mana), such as a Treasure's `{T}`, Sacrifice this permanent, does nothing here
/// and is not counted as a mana source by the readers that ask after one. Paying such a
/// cost is 602.2 (to activate is to pay its costs) and 118.3 ("A player can’t pay a cost
/// without having the necessary resources to pay it fully"); the difference is recorded
/// as an ignored known-bug test below.
pub fn r605_3a_mana_abilities(
    mut actions: MessageReader<actions::PlayerAction>,
    mut rejected: MessageWriter<actions::Rejected>,
    mut commands: Commands,
    mut sets: ParamSet<(datalog::Answers, Query<&mut cards::ManaPool>)>,
    mut failures: ResMut<datalog::TranslationFailures>,
    state: Res<turns::TurnState>,
    payment: Res<stack::ResolutionPayment>,
    attack_costs: Res<turns::PendingAttackCosts>,
    permanents: TappablePermanent<'_, '_>,
    assisting: Query<'_, '_, (&'static stack::CastingStage, &'static stack::AssistChosen)>,
) {
    let state = state.into_inner();
    let payment = payment.into_inner();
    let attack_costs = attack_costs.into_inner();
    let mut activations = Vec::new();
    {
        let answers = sets.p0();
        for action in actions.read() {
            let actions::Action::ActivateManaAbility { source, produces } = &action.action else {
                continue;
            };
            let produces = *produces;
            let permanent = *source;
            let Ok((controller, tapped)) = permanents.get(permanent) else {
                continue;
            };
            let activated_abilities = answers.rules.activated_abilities(permanent);
            let Some((index, cost)) =
                activated_abilities.iter().enumerate().find_map(|(index, ability)| match ability {
                    abilities::ActivatedAbility::Mana {
                        cost,
                        produces: ability_produces,
                        ..
                    } if *ability_produces == produces => Some((index, cost)),
                    _ => None,
                })
            else {
                continue;
            };
            if !cost.tap_alone() {
                continue;
            }
            let permission = datalog::Solver::legality_or_illegal(
                &answers,
                &events::Activate {
                    permanent,
                    player: action.player,
                    permanent_symbols: 1,
                    ability: u32::try_from(index).unwrap_or(0),
                },
                action.player,
                &mut failures,
            );
            bevy::log::trace!(target: "verdigris::605.3a", ?permanent, ?permission, "mana");
            let is_assisting = assisting.iter().any(|(stage, chosen)| {
                matches!(stage, stack::CastingStage::AwaitingAssistPayment)
                    && **chosen == action.player
            });
            let paying_attack_cost = attack_costs
                .iter()
                .any(|costs| costs.locked_mana.is_some() && costs.player == action.player);
            let lacks_priority = state.priority.holder != Some(action.player)
                && payment.is_none_or(|(_, payer, _)| payer != action.player)
                && !is_assisting
                && !paying_attack_cost;
            bevy::log::debug!(
                target: "verdigris::605.3a",
                ?permanent,
                player = ?action.player,
                lacks_priority,
                paying_attack_cost,
                pending_attack_costs = ?attack_costs.0.len(),
                "whether a mana ability may be activated"
            );
            if lacks_priority
                || **controller != action.player
                || tapped.is_some()
                || (!is_assisting
                    && !paying_attack_cost
                    && permission != Some(rules::Legality::Legal))
            {
                rejected.write(actions::Rejected::CannotActivateManaAbility { permanent });
                continue;
            }
            activations.push((*action.player, permanent, produces));
        }
    }
    let mut pools = sets.p1();
    for (player, permanent, produces) in activations {
        let Ok(mut pool) = pools.get_mut(player) else {
            rejected.write(actions::Rejected::CannotActivateManaAbility { permanent });
            continue;
        };
        *pool = pool.plus(produces.mana_symbol());
        commands.entity(permanent).insert(cards::Tapped);
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::actions;
    use crate::cards;
    use crate::mana;
    use crate::testing::*;
    use crate::turns;
    use vocabulary::card_text::{another_creature, one, sacrifice, tap};
    use vocabulary::prelude::{THIS, card, cost, logic, pt};
    use vocabulary::terms;

    #[test]
    fn reliquary_tower_taps_for_one_colorless_mana() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([P1.battlefield([RELIQUARY_TOWER]), P2]);
        let [tower] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RELIQUARY_TOWER)?;

        game.play([p1.activate_ability(tower.mana_ability(cards::ManaType::Colorless))])?;

        assert_eq!(game.mana_pool(p1), mana![C]);
        assert!(game.last_rejection().is_none());
        assert!(game.is_tapped(tower));
        Ok(())
    }

    #[test]
    fn a_tapped_reliquary_tower_cannot_tap_for_colorless() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([P1.battlefield([RELIQUARY_TOWER]), P2]);
        let [tower] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RELIQUARY_TOWER)?;
        game.act(
            p1,
            actions::Action::ActivateManaAbility {
                source: tower.into(),
                produces: cards::ManaType::Colorless,
            },
        )?;

        game.act(
            p1,
            actions::Action::ActivateManaAbility {
                source: tower.into(),
                produces: cards::ManaType::Colorless,
            },
        )?;

        assert_eq!(game.mana_pool(p1), mana![C]);
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotActivateManaAbility {
                permanent: tower.into()
            })
        );
        Ok(())
    }

    #[test]
    fn reliquary_tower_cannot_tap_without_priority() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([P1.battlefield([RELIQUARY_TOWER]), P2]);
        let [tower] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RELIQUARY_TOWER)?;
        game.play([p1.pass_priority()])?;

        game.act(
            p1,
            actions::Action::ActivateManaAbility {
                source: tower.into(),
                produces: cards::ManaType::Colorless,
            },
        )?;

        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        assert!(!game.is_tapped(tower));
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotActivateManaAbility {
                permanent: tower.into()
            })
        );
        Ok(())
    }

    #[test]
    fn reliquary_tower_asked_for_green_is_rejected_once_and_stays_untapped() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([P1.battlefield([RELIQUARY_TOWER]), P2]);
        let [tower] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RELIQUARY_TOWER)?;

        game.act(
            p1,
            actions::Action::ActivateManaAbility {
                source: tower.into(),
                produces: cards::ManaType::from(cards::Color::Green),
            },
        )?;

        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        assert!(!game.is_tapped(tower));
        assert_eq!(game.rejection_count(), 1);
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotActivateManaAbility {
                permanent: tower.into()
            })
        );
        Ok(())
    }

    #[test]
    fn three_towers_pay_the_generic_cost_of_darksteel_myr() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DARKSTEEL_MYR]).battlefield([
                RELIQUARY_TOWER,
                RELIQUARY_TOWER,
                RELIQUARY_TOWER,
            ]),
            P2,
        ]);
        let [tower_1, tower_2, tower_3] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<3>(RELIQUARY_TOWER)?;
        let [myr] = game.player(p1).cards_in(HAND).exactly::<1>(DARKSTEEL_MYR)?;

        game.play([
            p1.activate_ability(tower_1.mana_ability(cards::ManaType::Colorless))
                .cast(myr)
                .activate_ability(tower_2.mana_ability(cards::ManaType::Colorless))
                .activate_ability(tower_3.mana_ability(cards::ManaType::Colorless))
                .end_turn(),
            p2.end_turn(),
        ])?;

        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        assert!(game.moved(myr).to(BATTLEFIELD).of(p1));
        Ok(())
    }

    #[test]
    fn haste_lets_a_summoning_sick_llanowar_elves_tap_for_mana() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([FOREST, TEST_HASTY_BANNER]).hand([LLANOWAR_ELVES]),
            P2,
        ]);
        let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        let [elf] = game.player(p1).cards_in(HAND).exactly::<1>(LLANOWAR_ELVES)?;

        game.play([
            p1.activate_ability(forest.ability()).cast(elf).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [elf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LLANOWAR_ELVES)?;
        assert!(game.has::<cards::SummoningSick>(elf));

        game.play([
            p1.activate_ability(elf.mana_ability(cards::ManaType::from(cards::Color::Green)))
        ])?;

        assert!(game.last_rejection().is_none());
        assert_eq!(game.mana_pool(p1), mana![G]);
        assert!(game.is_tapped(elf));
        Ok(())
    }

    #[test]
    fn a_summoning_sick_llanowar_elves_cannot_tap_for_mana() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([FOREST]).hand([LLANOWAR_ELVES]), P2]);
        let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        let [elf] = game.player(p1).cards_in(HAND).exactly::<1>(LLANOWAR_ELVES)?;

        game.play([
            p1.activate_ability(forest.ability()).cast(elf).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [elf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LLANOWAR_ELVES)?;
        assert!(game.has::<cards::SummoningSick>(elf));

        game.act(
            p1,
            actions::Action::ActivateManaAbility {
                source: elf.into(),
                produces: cards::ManaType::from(cards::Color::Green),
            },
        )?;

        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotActivateManaAbility {
                permanent: elf.into()
            })
        );
        assert!(!game.is_tapped(elf));

        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p2.end_turn(), p1.end_turn()])?;
        game.play([
            p1.pass_to(turns::Step::PrecombatMain),
            p2.pass_to(turns::Step::PrecombatMain),
        ])?;

        assert!(!game.has::<cards::SummoningSick>(elf));
        let [elf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LLANOWAR_ELVES)?;
        assert_eq!(game.priority_player(), Some(p1.id));
        let rejections = game.rejection_count();
        game.act(
            p1,
            actions::Action::ActivateManaAbility {
                source: elf.into(),
                produces: cards::ManaType::from(cards::Color::Green),
            },
        )?;
        assert_eq!(game.rejection_count(), rejections);
        assert_eq!(game.mana_pool(p1), mana![G]);
        assert!(game.is_tapped(elf));
        Ok(())
    }

    const TAP_AND_SACRIFICE_OTHER_MANA: Card = Card {
        name: TestCardName("Test Tap And Sacrifice Other Mana"),
        definition: || {
            card! {
                cards::creature("Test Tap And Sacrifice Other Mana", cost![1, G], pt!(2, 2));
                terms::ActivatedAbility::Mana {
                    cost: (tap(THIS) & sacrifice(one(another_creature()))).into(),
                    produces: logic::ManaType::Colorless,
                    zone: terms::ZoneName::Battlefield,
                    timing: terms::Timing::Instant,
                },
            }
        },
    };
    const TAP_AND_SACRIFICE_THIS_MANA: Card = Card {
        name: TestCardName("Test Tap And Sacrifice This Mana"),
        definition: || {
            card! {
                cards::creature("Test Tap And Sacrifice This Mana", cost![1, G], pt!(2, 2));
                terms::ActivatedAbility::Mana {
                    cost: (tap(THIS) & sacrifice(THIS)).into(),
                    produces: logic::ManaType::Colorless,
                    zone: terms::ZoneName::Battlefield,
                    timing: terms::Timing::Instant,
                },
            }
        },
    };

    #[test]
    fn a_mana_ability_with_a_sacrifice_cost_other_than_tap_does_nothing() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([
            P1.battlefield([TAP_AND_SACRIFICE_OTHER_MANA, GRIZZLY_BEARS]),
            P2,
        ]);
        let [source] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TAP_AND_SACRIFICE_OTHER_MANA)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.activate_ability(source.mana_ability(cards::ManaType::Colorless))])?;

        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        assert!(!game.is_tapped(source));
        assert!(game.card(bears).is_in(BATTLEFIELD).of(p1));
        Ok(())
    }

    #[test]
    #[ignore = "known bug: a mana ability costing tap(THIS) & sacrifice(THIS) does nothing (605.3a pays only {T}); expected: the mana and this permanent sacrificed, as paying a cost (602.2, 118.3); fix: pay a SelfCost sacrifice in r605_3a and count it in tap_alone readers"]
    fn a_mana_ability_that_taps_and_sacrifices_this_gains_mana_and_sacrifices_this() -> TestResult {
        let (mut game, [p1, ..]) =
            MockGame::new([P1.battlefield([TAP_AND_SACRIFICE_THIS_MANA]), P2]);
        let [source] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TAP_AND_SACRIFICE_THIS_MANA)?;

        game.play([p1.activate_ability(source.mana_ability(cards::ManaType::Colorless))])?;

        assert_eq!(game.mana_pool(p1), mana![C]);
        assert!(game.moved(source).to(GRAVEYARD).of(p1));
        Ok(())
    }
}

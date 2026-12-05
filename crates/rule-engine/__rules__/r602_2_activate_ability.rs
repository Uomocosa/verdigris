use bevy::prelude::{Commands, Has, MessageReader, MessageWriter, Query, Res, With};

use crate::abilities;
use crate::actions;
use crate::cards;
use crate::stack;
use crate::turns;
use crate::zones;

type ActivatedPermanent<'w, 's> = Query<
    'w,
    's,
    (
        &'static cards::CardDefinition,
        &'static cards::Controller,
        Option<&'static cards::Tapped>,
        Has<cards::Creature>,
        Has<cards::SummoningSick>,
    ),
    With<cards::OnBattlefield>,
>;

/// 602.2. To activate an ability is to put it onto the stack and pay its costs, so that it will
/// eventually resolve and have its effect. Only an object’s controller (or its owner, if it doesn’t
/// have a controller) can activate its activated ability unless the object specifically says
/// otherwise. Activating an ability follows the steps listed below, in order. If, at any point
/// during the activation of an ability, a player is unable to comply with any of those steps, the
/// activation is illegal; the game returns to the moment before that ability started to be
/// activated (see rule 732, “Handling Illegal Actions”). Announcements and payments can’t be
/// altered after they’ve been made.
///
/// # See also
///
/// 602.2a The player announces that they are activating the ability. If an activated ability is
/// being activated from a hidden zone, the card that has that ability is revealed (see rule
/// 701.20a). That ability is created on the stack as an object that’s not a card. It becomes the
/// topmost object on the stack. It has the text of the ability that created it, and no other
/// characteristics. Its controller is the player who activated the ability. The ability remains
/// on the stack until it’s countered, it resolves, or an effect moves it elsewhere.
///
/// 602.2b The remainder of the process for activating an ability is identical to the process for
/// casting a spell listed in rules 601.2b–i. Those rules apply to activating an ability just as
/// they apply to casting a spell. An activated ability’s analog to a spell’s mana cost (as
/// referenced in rule 601.2f) is its activation cost.
///
/// 602.5a A creature’s activated ability with the tap symbol ({T}) or the untap symbol ({Q}) in its
/// activation cost can’t be activated unless the creature has been under its controller’s control
/// since the start of their most recent turn. Ignore this rule for creatures with haste (see rule
/// 702.10).
///
/// 107.6. The untap symbol is {Q}. The untap symbol in an activation cost means “Untap this
/// permanent.” A permanent that’s already untapped can’t be untapped again to pay the cost. A
/// creature’s activated ability with the untap symbol in its activation cost can’t be activated
/// unless the creature has been under its controller’s control continuously since their most
/// recent turn began. See rule 302.6.
///
/// 302.6. A creature’s activated ability with the tap symbol or the untap symbol in its activation
/// cost can’t be activated unless the creature has been under its controller’s control continuously
/// since their most recent turn began. A creature can’t attack unless it has been under its
/// controller’s control continuously since their most recent turn began. This rule is informally
/// called the “summoning sickness” rule.
///
/// 117.3c If a player has priority when they cast a spell, activate an ability, or take a special
/// action, that player receives priority afterward.
///
/// # Notes
///
/// The mana part of the activation cost is paid by 601.2g/h from the `UnpaidCost` marker placed on
/// the stack object. The `{Q}` payment removes `Tapped` directly, mirroring how `r605_3a` pays
/// `{T}` rather than announcing an `Untap` event, whose pipeline is registered only for the untap
/// step. 701.26b says "To untap a permanent, rotate it back to the upright position from a sideways
/// position. Only tapped permanents can be untapped." Both cost symbols therefore skip the event
/// pipeline, so a "whenever ... becomes untapped" trigger does not fire for either today.
/// 702.10c's haste waiver for `{T}`/`{Q}` is not modelled: Hateflayer has no haste.
pub fn r602_2_activate_ability(
    mut actions: MessageReader<actions::PlayerAction>,
    mut rejected: MessageWriter<actions::Rejected>,
    mut commands: Commands,
    state: Res<turns::TurnState>,
    permanents: ActivatedPermanent<'_, '_>,
    zones: zones::ZoneLookup,
) {
    let Some(stack) = zones.find(zones::ZoneName::Stack, None) else {
        return;
    };
    let state = state.into_inner();
    for action in actions.read() {
        let actions::Action::ActivateAbility { source } = &action.action else {
            continue;
        };
        let permanent = *source;
        let reject = || actions::Rejected::CannotActivateAbility { permanent };
        let Ok((definition, controller, tapped, is_creature, is_summoning_sick)) =
            permanents.get(permanent)
        else {
            rejected.write(reject());
            continue;
        };
        let Some(abilities::ActivatedAbility::Effect { cost, effect }) = definition
            .activated_abilities()
            .find(|ability| matches!(ability, abilities::ActivatedAbility::Effect { .. }))
        else {
            rejected.write(reject());
            continue;
        };
        let uses_tap_symbol = cost.permanent.is_some();
        if state.priority.holder != Some(action.player)
            || **controller != action.player
            || (cost.permanent == Some(abilities::PermanentActivation::Untap) && tapped.is_none())
            || (cost.permanent == Some(abilities::PermanentActivation::Tap) && tapped.is_some())
            || (uses_tap_symbol && is_creature && is_summoning_sick)
        {
            rejected.write(reject());
            continue;
        }
        commands.spawn((
            zones::InZone(stack),
            *controller,
            stack::AbilityOnStack {
                source: permanent,
                intervening_if: None,
                effect: (**effect).clone(),
                event_args: stack::TriggerEventArgs::EMPTY,
            },
            stack::UnpaidCost {
                mana: cost.mana,
                permanent: cost.permanent,
            },
        ));
        if cost.permanent == Some(abilities::PermanentActivation::Untap) {
            commands.entity(permanent).remove::<cards::Tapped>();
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::MINUS_ONE_MINUS_ONE;
    use crate::MONSTROUS;
    use crate::PLUS_ONE_PLUS_ONE;
    use crate::actions;
    use crate::cards;
    use crate::counters;
    use crate::events;
    use crate::mana;
    use crate::stack;
    use crate::testing::*;

    #[test]
    fn an_untapped_permanent_cannot_activate_an_untap_cost_ability() -> TestResult {
        let (mut game, [p1, ..]) =
            MockGame::new([P1.battlefield([HATEFLAYER]).mana_pool(mana![2, R]), P2]);
        let [hateflayer] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HATEFLAYER)?;

        game.act(
            p1,
            actions::Action::ActivateAbility {
                source: hateflayer.into(),
            },
        )?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotActivateAbility {
                permanent: hateflayer.into()
            })
        );
        assert!(game.stack().is_empty());
        assert!(!game.is_tapped(hateflayer));
        Ok(())
    }

    #[test]
    #[ignore = "needs a fixture or effect that taps a summoning-sick creature: 302.6"]
    fn a_summoning_sick_tapped_hateflayer_cannot_activate_its_ability() {}

    #[test]
    fn a_tapped_hateflayer_untaps_and_deals_five_wither_counters() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield_tapped([HATEFLAYER]).mana_pool(mana![2, R]),
            P2.battlefield([SPHINX_OF_THE_SECOND_SUN]),
        ]);
        let [hateflayer] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HATEFLAYER)?;
        let [sphinx] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(SPHINX_OF_THE_SECOND_SUN)?;

        game.play([p1.activate_ability(hateflayer.activated_ability()).targeting(sphinx)])?;

        assert!(game.last_rejection().is_none());
        assert!(game.stack().has_trigger(HATEFLAYER.trigger()));
        let [ability] = game.stack().exactly_trigger::<1>(HATEFLAYER.trigger())?;
        let instance = game.get::<stack::AbilityOnStack>(ability).unwrap();
        assert_eq!(instance.source, *hateflayer);
        assert_eq!(game.get::<stack::ChosenTarget>(ability).unwrap().0, *sphinx);
        assert_eq!(*game.get::<cards::Controller>(ability).unwrap(), p1.id);
        assert!(!game.is_tapped(hateflayer));
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        assert_eq!(game.priority_player(), Some(p1.id));

        game.play([p1.pass_priority(), p2.pass_priority()])?;

        let mut expected = counters::Counters::default();
        expected.add(MINUS_ONE_MINUS_ONE, 5);
        assert_eq!(game.get::<counters::Counters>(sphinx), Some(expected));
        assert_eq!(game.pt(sphinx), Some(crate::pt!(1, 1)));
        assert_eq!(game.damage(sphinx), 0);
        assert!(
            game.did_rows::<events::PutCounters>()
                .iter()
                .any(|row| row.arg == *events::PutCounters::AMOUNT
                    && row.value == frogmyr::Value::Int(5))
        );
        Ok(())
    }

    #[test]
    fn monstrosity_adds_counters_and_marks_the_permanent_only_once() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([NESSIAN_ASP]).mana_pool(mana![12, G, G]), P2]);
        let [asp] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(NESSIAN_ASP)?;

        game.play([p1.activate_ability(asp.activated_ability())])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let mut monstrous = counters::Counters::default();
        monstrous.add(PLUS_ONE_PLUS_ONE, 4);
        assert_eq!(game.get::<counters::Counters>(asp), Some(monstrous.clone()));
        assert_eq!(game.pt(asp), Some(crate::pt!(8, 9)));
        assert!(game.get::<cards::Designations>(asp).is_some_and(|held| held.contains(MONSTROUS)));

        game.play([p1.activate_ability(asp.activated_ability())])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.get::<counters::Counters>(asp), Some(monstrous));
        Ok(())
    }

    #[test]
    fn hateflayer_deals_its_last_known_power_as_wither_counters_when_destroyed_in_response()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield_tapped([HATEFLAYER]).mana_pool(mana![2, R]),
            P2.battlefield([SPHINX_OF_THE_SECOND_SUN]).hand([MURDER]).mana_pool(mana![1, B, B]),
        ]);
        let [hateflayer] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HATEFLAYER)?;
        let [sphinx] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(SPHINX_OF_THE_SECOND_SUN)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;

        game.play([
            p1.activate_ability(hateflayer.activated_ability()).targeting(sphinx).pass_priority(),
            p2.cast(murder).targeting(hateflayer).pass_priority(),
            p1.pass_priority(),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert!(game.moved(hateflayer).to(GRAVEYARD).of(p1));
        let mut expected = counters::Counters::default();
        expected.add(MINUS_ONE_MINUS_ONE, 5);
        assert_eq!(game.get::<counters::Counters>(sphinx), Some(expected));
        assert_eq!(game.pt(sphinx), Some(crate::pt!(1, 1)));
        assert_eq!(game.damage(sphinx), 0);
        assert!(
            game.did_rows::<events::PutCounters>()
                .iter()
                .any(|row| row.arg == *events::PutCounters::AMOUNT
                    && row.value == frogmyr::Value::Int(5))
        );
        Ok(())
    }

    #[test]
    fn hateflayer_ability_does_nothing_when_its_target_dies_in_response() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield_tapped([HATEFLAYER]).mana_pool(mana![2, R]),
            P2.battlefield([SPHINX_OF_THE_SECOND_SUN]).hand([MURDER]).mana_pool(mana![1, B, B]),
        ]);
        let [hateflayer] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HATEFLAYER)?;
        let [sphinx] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(SPHINX_OF_THE_SECOND_SUN)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;

        game.play([
            p1.activate_ability(hateflayer.activated_ability()).targeting(sphinx).pass_priority(),
            p2.cast(murder).targeting(sphinx).pass_priority(),
            p1.pass_priority(),
        ])?;
        let [sphinx_buried] =
            game.player(p2).cards_in(GRAVEYARD).exactly::<1>(SPHINX_OF_THE_SECOND_SUN)?;
        let [murder_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(MURDER)?;
        game.play([p2.arrange_graveyard([sphinx_buried, murder_buried])])?;
        game.pass_priority_all()?;

        assert!(game.card(sphinx_buried).is_in(GRAVEYARD).of(p2));
        assert!(game.moved(sphinx).to(GRAVEYARD).of(p2));
        assert!(game.stack().is_empty());
        assert_eq!(game.did_rows::<events::PutCounters>(), Vec::new());
        assert!(game.card(hateflayer).is_in(BATTLEFIELD).of(p1));
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        Ok(())
    }

    #[test]
    fn a_pumped_hateflayer_deals_its_last_known_power_as_wither_counters_after_dying() -> TestResult
    {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield_tapped([HATEFLAYER]).hand([GIANT_GROWTH]).mana_pool(mana![2, R, G]),
            P2.battlefield([SPHINX_OF_THE_SECOND_SUN]).hand([MURDER]).mana_pool(mana![1, B, B]),
        ]);
        let [hateflayer] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HATEFLAYER)?;
        let [growth] = game.player(p1).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;
        let [sphinx] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(SPHINX_OF_THE_SECOND_SUN)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;

        game.play([
            p1.cast(growth).targeting(hateflayer).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([
            p1.activate_ability(hateflayer.activated_ability()).targeting(sphinx).pass_priority(),
            p2.cast(murder).targeting(hateflayer).pass_priority(),
            p1.pass_priority(),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert!(game.moved(hateflayer).to(GRAVEYARD).of(p1));
        assert!(game.did_rows::<events::PutCounters>().iter().any(|row| {
            row.arg == *events::PutCounters::AMOUNT && row.value == frogmyr::Value::Int(8)
        }));
        Ok(())
    }

    #[test]
    fn an_unpayable_activation_is_illegal_and_leaves_the_permanent_tapped() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield_tapped([HATEFLAYER]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [hateflayer] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HATEFLAYER)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        let err = game
            .play([p1.activate_ability(hateflayer.activated_ability()).targeting(bears)])
            .unwrap_err();

        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotActivateAbility {
                permanent: hateflayer.into()
            })
        );
        assert!(game.stack().is_empty());
        assert!(game.is_tapped(hateflayer));
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        Ok(())
    }
}

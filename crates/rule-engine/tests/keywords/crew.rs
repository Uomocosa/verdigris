use crate::actions;
use crate::cards;
use crate::events;
use crate::mana;
use crate::rules;
use crate::testing::*;
use crate::{BATTLEFIELD, HAND};
use bevy::ecs::system::RunSystemOnce;
use magic_vocabulary::prelude::VEHICLE;
use magic_vocabulary::terms;

#[test]
fn crew_taps_another_creature_and_the_vehicle_becomes_a_creature_until_end_of_turn() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([SKY_SKIFF, GRIZZLY_BEARS]), P2]);
    let [skiff] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SKY_SKIFF)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    assert_eq!(
        game.pt(skiff),
        None,
        "301.7a: a Vehicle that is not a creature has no P/T"
    );

    game.play([p1.activate_ability(skiff.activated_ability())])?;
    assert!(
        game.pending_choice().is_some(),
        "702.122a: choosing who crews is asked"
    );
    game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
    let rejection_after_act = game.last_rejection().cloned();
    game.tick();
    game.tick();
    assert_eq!(rejection_after_act, None, "the crew choice was rejected");
    assert_eq!(
        game.pending_choice(),
        None,
        "the crew choice is still pending"
    );
    assert!(game.is_tapped(bears));
    assert!(!game.is_tapped(skiff));

    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.tick();
    game.tick();
    assert_eq!(game.pt(skiff), Some(crate::pt!(2, 3)));
    assert!(game.has::<cards::Creature>(skiff));
    game.app
        .world_mut()
        .run_system_once(move |answers: rules::Rules| {
            let types = answers.characteristics(*skiff, false).types;
            assert!(types.contains(&cards::CardType::Artifact));
            assert!(types.contains(&cards::CardType::Creature));
            assert!(answers.characteristics(*skiff, false).subtypes.contains(VEHICLE));
        })
        .unwrap();

    game.play([p1.end_turn(), p2.end_turn()])?;
    assert_eq!(game.pt(skiff), None, "until end of turn");
    assert!(!game.has::<cards::Creature>(skiff));
    Ok(())
}

#[test]
fn an_animated_vehicle_can_crew_another_vehicle() -> TestResult {
    let (mut game, [p1, p2]) =
        MockGame::new([P1.battlefield([SKY_SKIFF, SKY_SKIFF, GRIZZLY_BEARS]), P2]);
    let [skiff_1, skiff_2] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(SKY_SKIFF)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

    game.play([p1.activate_ability(skiff_1.activated_ability())])?;
    game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.tick();
    game.tick();
    assert_eq!(game.pt(skiff_1), Some(crate::pt!(2, 3)));
    assert!(game.has::<cards::Creature>(skiff_1));

    game.play([p1.activate_ability(skiff_2.activated_ability())])?;
    assert_eq!(game.last_rejection().cloned(), None);
    game.act(p1, actions::Action::Choose(vec![skiff_1.into()]))?;
    let rejection = game.last_rejection().cloned();
    game.tick();
    game.tick();
    assert_eq!(
        rejection, None,
        "an animated Vehicle may crew another Vehicle"
    );
    assert!(game.is_tapped(skiff_1));
    assert!(!game.is_tapped(skiff_2));
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.tick();
    game.tick();
    assert_eq!(game.pt(skiff_2), Some(crate::pt!(2, 3)));
    assert!(game.has::<cards::Creature>(skiff_2));
    Ok(())
}

#[test]
fn choosing_too_little_total_power_is_rejected_and_the_pick_stays_open() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([SKY_SKIFF, GRIZZLY_BEARS]), P2]);
    let [skiff] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SKY_SKIFF)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

    game.play([p1.activate_ability(skiff.activated_ability())])?;
    game.act(p1, actions::Action::Choose(Vec::new()))?;
    assert_eq!(
        game.last_rejection().cloned(),
        Some(actions::Rejected::InvalidChoice {
            player: p1.id,
            why: actions::ChoiceWhy::TotalPowerTooLow {
                at_least: 1,
                total: 0
            },
        })
    );
    assert!(game.pending_choice().is_some());
    assert!(!game.is_tapped(bears));

    game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
    game.tick();
    game.tick();
    assert!(game.is_tapped(bears));
    Ok(())
}

#[test]
fn crew_without_enough_total_power_cannot_be_activated() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([SKY_SKIFF]), P2]);
    let [skiff] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SKY_SKIFF)?;
    let skiff_ability = actions::Action::ActivateAbility {
        source: skiff.into(),
        ability: terms::AbilityIndex(0),
    };

    game.act(p1, skiff_ability.clone())?;
    assert_eq!(
        game.last_rejection().cloned(),
        Some(actions::Rejected::CannotActivateAbility {
            permanent: skiff.into()
        })
    );
    assert!(game.stack().is_empty());
    assert!(game.pending_choice().is_none());
    let listed = game
        .app
        .world()
        .resource::<actions::LegalActions>()
        .actions
        .iter()
        .find(|(action, _)| action == &skiff_ability)
        .map(|(_, legality)| legality.clone());
    assert!(
        matches!(&listed, Some(rules::Legality::Illegal(reasons)) if reasons.contains(&rules::Why::Restriction(events::activate::TAP_OTHERS_UNPAYABLE))),
        "the crew activation is listed illegal with no creature to tap: {listed:?}"
    );
    Ok(())
}

#[test]
fn a_summoning_sick_creature_may_crew_a_vehicle() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([SKY_SKIFF]).hand([GRIZZLY_BEARS]).mana_pool(mana![1, G]),
        P2,
    ]);
    let [skiff] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SKY_SKIFF)?;
    let [bears_in_hand] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;

    game.play([p1.cast(bears_in_hand).pass_priority(), p2.pass_priority()])?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    assert!(game.has::<cards::SummoningSick>(bears));

    game.play([p1.activate_ability(skiff.activated_ability())])?;
    assert_eq!(game.last_rejection().cloned(), None);
    game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
    game.tick();
    game.tick();
    assert!(
        game.is_tapped(bears),
        "302.6 only restricts tap-symbol abilities and attacking"
    );
    Ok(())
}

#[test]
fn crewing_twice_is_legal_and_the_vehicle_stays_a_creature() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([SKY_SKIFF, GRIZZLY_BEARS, GRIZZLY_BEARS]),
        P2,
    ]);
    let [skiff] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SKY_SKIFF)?;
    let [bears_1, bears_2] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;

    game.play([p1.activate_ability(skiff.activated_ability())])?;
    game.act(p1, actions::Action::Choose(vec![bears_1.into()]))?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.tick();
    game.tick();
    assert_eq!(game.pt(skiff), Some(crate::pt!(2, 3)));

    game.play([p1.activate_ability(skiff.activated_ability())])?;
    assert_eq!(game.last_rejection().cloned(), None);
    game.act(p1, actions::Action::Choose(vec![bears_2.into()]))?;
    game.tick();
    game.tick();
    assert!(game.is_tapped(bears_2));
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.tick();
    game.tick();
    assert_eq!(game.pt(skiff), Some(crate::pt!(2, 3)));
    Ok(())
}

#[test]
fn a_vehicle_cannot_crew_itself() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([SKY_SKIFF, GRIZZLY_BEARS, GRIZZLY_BEARS]),
        P2,
    ]);
    let [skiff] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SKY_SKIFF)?;
    let [bears_1, bears_2] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;

    game.play([p1.activate_ability(skiff.activated_ability())])?;
    game.act(p1, actions::Action::Choose(vec![bears_1.into()]))?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.tick();
    game.tick();
    assert_eq!(game.pt(skiff), Some(crate::pt!(2, 3)));

    game.play([p1.activate_ability(skiff.activated_ability())])?;
    game.act(p1, actions::Action::Choose(vec![skiff.into()]))?;
    assert_eq!(
        game.last_rejection().cloned(),
        Some(actions::Rejected::InvalidChoice {
            player: p1.id,
            why: actions::ChoiceWhy::NotAllowed(skiff.into()),
        }),
        "702.122a: tap any number of *other* creatures"
    );
    assert!(game.pending_choice().is_some());
    assert!(!game.is_tapped(skiff));

    game.act(p1, actions::Action::Choose(vec![bears_2.into()]))?;
    game.tick();
    game.tick();
    assert!(game.is_tapped(bears_2));
    Ok(())
}

#[test]
fn giant_growth_on_a_crewed_vehicle_gives_5_6_until_end_of_turn() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([SKY_SKIFF, GRIZZLY_BEARS]).hand([GIANT_GROWTH]).mana_pool(mana![G]),
        P2,
    ]);
    let [skiff] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SKY_SKIFF)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [growth] = game.player(p1).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;

    game.play([p1.activate_ability(skiff.activated_ability())])?;
    game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.tick();
    game.tick();
    assert_eq!(game.pt(skiff), Some(crate::pt!(2, 3)));

    game.play([
        p1.cast(growth).targeting(skiff).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.tick();
    game.tick();
    assert_eq!(game.pt(skiff), Some(crate::pt!(5, 6)));

    game.play([p1.end_turn(), p2.end_turn()])?;
    assert_eq!(game.pt(skiff), None);
    assert!(!game.has::<cards::Creature>(skiff));
    Ok(())
}

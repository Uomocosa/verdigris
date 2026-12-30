use crate::BATTLEFIELD;
use crate::GRAVEYARD;
use crate::HAND;
use crate::SADDLED;
use crate::actions;
use crate::cards;
use crate::events;
use crate::mana;
use crate::pt;
use crate::rules;
use crate::testing::*;
use crate::turns;
use bevy::prelude::Entity;
use magic_vocabulary::terms;

#[test]
fn saddle_cannot_be_activated_during_combat_but_is_legal_in_the_main_phase() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::builder()
        .turn(1, turns::Step::DeclareAttackers)
        .players([P1.battlefield([ALACRIAN_JAGUAR, GRIZZLY_BEARS]), P2]);
    let [jaguar] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ALACRIAN_JAGUAR)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

    game.act(
        p1,
        actions::Action::ActivateAbility {
            source: jaguar.into(),
            ability: terms::AbilityIndex(0),
        },
    )?;
    assert_eq!(
        game.last_rejection().cloned(),
        Some(actions::Rejected::CannotActivateAbility {
            permanent: jaguar.into()
        }),
        "702.171a: saddle only as a sorcery, and DeclareAttackers is not a main phase"
    );
    assert!(game.stack().is_empty());
    assert!(!game.is_tapped(bears));
    assert!(game.pending_choice().is_none());

    game.play([
        p1.pass_to(turns::Step::PostcombatMain),
        p2.pass_to(turns::Step::PostcombatMain),
        p1.activate_ability(jaguar.activated_ability()),
    ])?;
    assert_eq!(game.last_rejection().cloned(), None);
    game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
    game.tick();
    game.tick();
    assert!(game.is_tapped(bears));
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.tick();
    game.tick();
    assert!(
        game.get::<cards::Designations>(jaguar).is_some_and(|held| held.contains(SADDLED)),
        "702.171a: in a main phase with an empty stack, saddle makes the Jaguar saddled"
    );
    Ok(())
}

#[test]
fn saddle_without_any_other_creature_cannot_be_activated() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([ALACRIAN_JAGUAR]), P2]);
    let [jaguar] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ALACRIAN_JAGUAR)?;
    let jaguar_ability = actions::Action::ActivateAbility {
        source: jaguar.into(),
        ability: terms::AbilityIndex(0),
    };

    game.act(p1, jaguar_ability.clone())?;
    assert_eq!(
        game.last_rejection().cloned(),
        Some(actions::Rejected::CannotActivateAbility {
            permanent: jaguar.into()
        }),
        "702.171a/118.3: no other creature, so nobody can pay the tap-others cost"
    );
    assert!(game.stack().is_empty());
    assert!(game.pending_choice().is_none());
    let listed = game
        .app
        .world()
        .resource::<actions::LegalActions>()
        .actions
        .iter()
        .find(|(action, _)| action == &jaguar_ability)
        .map(|(_, legality)| legality.clone());
    assert!(
        matches!(&listed, Some(rules::Legality::Illegal(reasons)) if reasons.contains(&rules::Why::Restriction(events::activate::TAP_OTHERS_UNPAYABLE))),
        "the saddle activation is listed illegal with no creature to tap: {listed:?}"
    );
    Ok(())
}

#[test]
fn a_mount_cannot_saddle_itself() -> TestResult {
    let (mut game, [p1, p2]) =
        MockGame::new([P1.battlefield([ALACRIAN_JAGUAR, GRIZZLY_BEARS]), P2]);
    let [jaguar] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ALACRIAN_JAGUAR)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

    game.play([p1.activate_ability(jaguar.activated_ability())])?;
    assert!(game.pending_choice().is_some());
    game.act(p1, actions::Action::Choose(vec![jaguar.into()]))?;
    assert_eq!(
        game.last_rejection().cloned(),
        Some(actions::Rejected::InvalidChoice {
            player: p1.id,
            why: actions::ChoiceWhy::NotAllowed(jaguar.into()),
        }),
        "702.171a: tap any number of *other* creatures, though the Jaguar is an untapped creature with power 4"
    );
    assert!(game.pending_choice().is_some());
    assert!(!game.is_tapped(jaguar));

    game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
    game.tick();
    game.tick();
    assert!(game.is_tapped(bears));
    assert!(!game.is_tapped(jaguar));
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.tick();
    game.tick();
    assert!(
        game.get::<cards::Designations>(jaguar).is_some_and(|held| held.contains(SADDLED)),
        "702.171a: paying with another creature saddles the Jaguar"
    );
    Ok(())
}

#[test]
fn a_jaguar_destroyed_in_response_to_its_saddle_ability_is_not_saddled_in_the_graveyard()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([ALACRIAN_JAGUAR, GRIZZLY_BEARS]),
        P2.hand([MURDER]).mana_pool(mana![1, B, B]),
    ]);
    let [jaguar] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ALACRIAN_JAGUAR)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;

    game.play([p1.activate_ability(jaguar.activated_ability())])?;
    game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
    game.tick();
    game.tick();
    assert!(
        game.is_tapped(bears),
        "702.171a: the cost was paid to activate saddle"
    );

    game.play([
        p1.pass_priority(),
        p2.cast(murder).targeting(jaguar).pass_priority(),
    ])?;
    game.pass_priority_all()?;
    game.pass_priority_all()?;
    game.tick();
    game.tick();

    assert!(game.moved(jaguar).to(GRAVEYARD).of(p1));
    assert!(game.stack().is_empty());
    let [jaguar_buried] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ALACRIAN_JAGUAR)?;
    assert!(
        game.get::<cards::Designations>(jaguar_buried).is_none_or(|held| !held.contains(SADDLED)),
        "702.171b: only permanents can be or become saddled, and the Jaguar is a card in the graveyard"
    );
    assert!(
        game.get::<cards::Designations>(jaguar).is_none_or(|held| !held.contains(SADDLED)),
        "702.171b: only permanents can be or become saddled, and the old Jaguar object left the battlefield"
    );
    Ok(())
}

#[test]
fn a_saddled_jaguar_gets_plus_two_plus_two_when_it_attacks_and_an_unsaddled_one_does_not()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([ALACRIAN_JAGUAR]), P2]);
    let [jaguar] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ALACRIAN_JAGUAR)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([jaguar]),
    ])?;
    let no_triggers: [Entity; 0] = [];
    assert_eq!(game.trigger_sources(), no_triggers);
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.pass_priority()?;
    assert_eq!(game.pt(jaguar), Some(pt!(4, 4)));

    let (mut game, [p1, p2]) =
        MockGame::new([P1.battlefield([ALACRIAN_JAGUAR, GRIZZLY_BEARS]), P2]);
    let [jaguar] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ALACRIAN_JAGUAR)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.activate_ability(jaguar.activated_ability())])?;
    game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
    game.tick();
    game.tick();
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.tick();
    game.tick();
    assert!(
        game.get::<cards::Designations>(jaguar).is_some_and(|held| held.contains(SADDLED)),
        "702.171a: the Jaguar is saddled before it attacks"
    );
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([jaguar]),
    ])?;
    assert!(game.trigger_sources().contains(&jaguar.into()));
    assert_eq!(game.pt(jaguar), Some(pt!(4, 4)));
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.pass_priority()?;
    assert_eq!(game.pt(jaguar), Some(pt!(6, 6)));
    Ok(())
}

use crate::BATTLEFIELD;
use crate::actions;
use crate::cards;
use crate::counters;
use crate::events;
use crate::rules;
use crate::testing::*;
use crate::turns;
use bevy::ecs::system::RunSystemOnce;
use magic_vocabulary::terms;

#[test]
fn stationing_puts_charge_counters_equal_to_the_tapped_creatures_power() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([BORG_SCOUT_SPHERE, GRIZZLY_BEARS, ALACRIAN_JAGUAR]),
        P2,
    ]);
    let [borg] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BORG_SCOUT_SPHERE)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [jaguar] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ALACRIAN_JAGUAR)?;
    assert_eq!(game.pt(borg), None, "721.2c: not a creature below 6+");

    game.play([p1.activate_ability(borg.activated_ability())])?;
    assert!(
        game.pending_choice().is_some(),
        "702.184a: choosing who stations is asked"
    );
    game.act(p1, actions::Action::Choose(Vec::new()))?;
    assert_eq!(
        game.last_rejection().cloned(),
        Some(actions::Rejected::InvalidChoice {
            player: p1.id,
            why: actions::ChoiceWhy::TooFew { min: 1 },
        }),
        "702.184a: station taps another creature, not none"
    );
    assert!(game.pending_choice().is_some());
    game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
    game.tick();
    game.tick();
    assert!(game.is_tapped(bears));
    assert!(!game.is_tapped(borg));
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.tick();
    game.tick();
    let mut two = counters::Counters::default();
    two.add(counters::CHARGE, 2);
    assert_eq!(game.get::<counters::Counters>(borg), Some(two));
    assert_eq!(
        game.pt(borg),
        None,
        "721.2b: below 6 charge counters it is not a creature"
    );
    assert!(!game.has::<cards::Creature>(borg));

    game.play([p1.activate_ability(borg.activated_ability())])?;
    game.act(p1, actions::Action::Choose(vec![jaguar.into()]))?;
    game.tick();
    game.tick();
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.tick();
    game.tick();
    let mut six = counters::Counters::default();
    six.add(counters::CHARGE, 6);
    assert_eq!(game.get::<counters::Counters>(borg), Some(six));
    assert_eq!(
        game.pt(borg),
        Some(crate::pt!(5, 5)),
        "721.2b: at 6+ it is a creature with its printed P/T"
    );
    assert!(game.has::<cards::Creature>(borg));
    game.app
        .world_mut()
        .run_system_once(move |answers: rules::Rules| {
            assert!(
                answers
                    .characteristics(*borg, false)
                    .keywords
                    .contains(&magic_vocabulary::keywords::flying()),
                "721.2a: at 6+ artifact creatures it controls have flying"
            );
        })
        .unwrap();
    Ok(())
}

#[test]
fn station_cannot_be_activated_at_instant_speed() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::builder()
        .turn(1, turns::Step::DeclareAttackers)
        .players([P1.battlefield([BORG_SCOUT_SPHERE, GRIZZLY_BEARS]), P2]);
    let [borg] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BORG_SCOUT_SPHERE)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

    game.act(
        p1,
        actions::Action::ActivateAbility {
            source: borg.into(),
            ability: terms::AbilityIndex(0),
        },
    )?;
    assert_eq!(
        game.last_rejection().cloned(),
        Some(actions::Rejected::CannotActivateAbility {
            permanent: borg.into()
        }),
        "702.184a: station only as a sorcery, and DeclareAttackers is not a main phase"
    );
    assert!(game.stack().is_empty());
    assert!(!game.is_tapped(bears));
    assert!(game.pending_choice().is_none());
    Ok(())
}

#[test]
fn station_without_another_creature_cannot_be_activated() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([BORG_SCOUT_SPHERE]), P2]);
    let [borg] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BORG_SCOUT_SPHERE)?;
    let borg_ability = actions::Action::ActivateAbility {
        source: borg.into(),
        ability: terms::AbilityIndex(0),
    };

    game.act(p1, borg_ability.clone())?;
    assert_eq!(
        game.last_rejection().cloned(),
        Some(actions::Rejected::CannotActivateAbility {
            permanent: borg.into()
        }),
        "702.184a/118.3: no other creature to tap, so the cost cannot be paid"
    );
    assert!(game.stack().is_empty());
    assert!(game.pending_choice().is_none());
    let listed = game
        .app
        .world()
        .resource::<actions::LegalActions>()
        .actions
        .iter()
        .find(|(action, _)| action == &borg_ability)
        .map(|(_, legality)| legality.clone());
    assert!(
        matches!(&listed, Some(rules::Legality::Illegal(reasons)) if reasons.contains(&rules::Why::Restriction(events::activate::TAP_OTHERS_UNPAYABLE))),
        "the station activation is listed illegal with no creature to tap: {listed:?}"
    );
    Ok(())
}

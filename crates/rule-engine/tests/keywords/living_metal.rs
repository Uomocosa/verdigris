use crate::cards;
use crate::mana;
use crate::rules;
use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, GRAVEYARD, HAND};
use bevy::ecs::system::RunSystemOnce;

#[test]
fn living_metal_makes_the_vehicle_a_creature_only_during_its_controllers_turn() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([OPTIMUS_PRIME_AUTOBOT_LEADER]), P2]);
    let [optimus] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(OPTIMUS_PRIME_AUTOBOT_LEADER)?;
    game.pass_priority()?;
    assert!(game.has::<cards::Creature>(optimus));
    assert_eq!(game.pt(optimus), Some(crate::pt!(6, 8)));
    game.app
        .world_mut()
        .run_system_once(move |answers: rules::Rules| {
            let types = answers.characteristics(*optimus, false).types;
            assert!(types.contains(&cards::CardType::Artifact));
            assert!(types.contains(&cards::CardType::Creature));
        })
        .unwrap();
    let (mut game, [p1, _p2]) = MockGame::builder()
        .turn(2, turns::Step::PrecombatMain)
        .players([P1.battlefield([OPTIMUS_PRIME_AUTOBOT_LEADER]), P2.active()]);
    let [optimus] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(OPTIMUS_PRIME_AUTOBOT_LEADER)?;
    game.pass_priority()?;
    assert!(!game.has::<cards::Creature>(optimus));
    assert_eq!(game.pt(optimus), None);
    game.app
        .world_mut()
        .run_system_once(move |answers: rules::Rules| {
            let types = answers.characteristics(*optimus, false).types;
            assert!(types.contains(&cards::CardType::Artifact));
            assert!(!types.contains(&cards::CardType::Creature));
        })
        .unwrap();
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([OPTIMUS_PRIME_AUTOBOT_LEADER])
            .hand([GIANT_GROWTH, MURDER])
            .mana_pool(mana![G, 1, B, B]),
        P2,
    ]);
    let [optimus] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(OPTIMUS_PRIME_AUTOBOT_LEADER)?;
    let [growth] = game.player(p1).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;
    let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
    game.play([
        p1.cast(growth).targeting(optimus).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.tick();
    game.tick();
    assert_eq!(
        game.pt(optimus),
        Some(crate::pt!(9, 11)),
        "613.1d: Living Metal is a creature on its controller's turn, so Giant Growth can target it"
    );
    assert_eq!(game.priority_player(), Some(p1.id));
    game.play([
        p1.cast(murder).targeting(optimus).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.tick();
    game.tick();
    assert!(game.moved(optimus).to(GRAVEYARD).of(p1));
    let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
        P1.battlefield([OPTIMUS_PRIME_AUTOBOT_LEADER]),
        P2.active().hand([GIANT_GROWTH]).mana_pool(mana![G]),
    ]);
    let [optimus] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(OPTIMUS_PRIME_AUTOBOT_LEADER)?;
    let [growth] = game.player(p2).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;
    game.tick();
    game.tick();
    assert!(!game.has::<cards::Creature>(optimus));
    assert_eq!(game.priority_player(), Some(p2.id));
    let err = game.play([p2.cast(growth)]).unwrap_err();
    let [growth_back] = game.player(p2).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;
    assert_eq!(
        err.rejection(),
        Some(&crate::actions::Rejected::NoLegalTargets {
            spell: growth_back.into()
        }),
        "613.1d: off-turn Living Metal is not a creature, so target creature has no legal target"
    );
    Ok(())
}

use crate::HAND;
use crate::cards;
use crate::counters;
use crate::mana;
use crate::rules;
use crate::testing::*;
use crate::{BATTLEFIELD, PLUS_ONE_PLUS_ONE};
use bevy::ecs::system::RunSystemOnce;

#[test]
fn casting_coastal_discovery_for_its_awaken_cost_puts_counters_on_a_land_and_makes_it_a_creature()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([FOREST]).hand([COASTAL_DISCOVERY]).mana_pool(mana![5, U]),
        P2,
    ]);
    let [discovery] = game.player(p1).cards_in(HAND).exactly::<1>(COASTAL_DISCOVERY)?;
    let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
    game.play([p1.cast(discovery).accept()])?;
    game.tick();
    game.tick();
    assert_eq!(
        game.last_rejection(),
        None,
        "accepting awaken: {:?}",
        game.last_rejection()
    );
    game.play([
        TestPlayerActions::of(p1).targeting(forest).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.pass_priority()?;
    assert!(game.has::<cards::Creature>(forest));
    assert_eq!(game.pt(forest), Some(crate::pt!(4, 4)));
    assert_eq!(
        game.get::<counters::Counters>(forest).map(|held| held.get(PLUS_ONE_PLUS_ONE)),
        Some(4)
    );
    assert!(
        game.get::<cards::EffectiveSubtypes>(forest)
            .is_some_and(|subtypes| subtypes.contains(vocabulary::prelude::ELEMENTAL)),
        "702.113a: the land is an Elemental"
    );
    game.app
        .world_mut()
        .run_system_once(move |answers: rules::Rules| {
            let characteristics = answers.characteristics(*forest, false);
            assert!(characteristics.types.contains(&cards::CardType::Land));
            assert!(characteristics.types.contains(&cards::CardType::Creature));
            assert!(
                characteristics
                    .keywords
                    .iter()
                    .any(|keyword| keyword.id == crate::keywords::haste().id),
                "702.113a: the awakened land has haste"
            );
        })
        .unwrap();
    game.player(p1).cards_in(HAND).exactly::<2>(GRIZZLY_BEARS)?;
    assert_eq!(game.mana_pool(p1), mana![]);
    Ok(())
}

#[test]
fn giant_growth_targets_an_awakened_land_as_a_creature() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([FOREST]).hand([COASTAL_DISCOVERY, GIANT_GROWTH]).mana_pool(mana![5, U, G]),
        P2,
    ]);
    let [discovery] = game.player(p1).cards_in(HAND).exactly::<1>(COASTAL_DISCOVERY)?;
    let [growth] = game.player(p1).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;
    let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
    game.play([p1.cast(discovery).accept()])?;
    game.tick();
    game.tick();
    assert_eq!(
        game.last_rejection(),
        None,
        "accepting awaken: {:?}",
        game.last_rejection()
    );
    game.play([
        TestPlayerActions::of(p1).targeting(forest).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.tick();
    game.tick();
    assert_eq!(game.pt(forest), Some(crate::pt!(4, 4)));
    assert_eq!(game.priority_player(), Some(p1.id));
    game.play([
        p1.cast(growth).targeting(forest).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.pass_priority()?;
    assert_eq!(
        game.pt(forest),
        Some(crate::pt!(7, 7)),
        "613.1d: an awakened land is a creature, so Giant Growth can target it"
    );
    game.assert_legal_actions_agree()?;
    Ok(())
}

#[test]
fn casting_coastal_discovery_for_its_mana_cost_only_draws_two_cards() -> TestResult {
    let (mut game, [p1, p2]) =
        MockGame::new([P1.hand([COASTAL_DISCOVERY]).mana_pool(mana![3, U]), P2]);
    let [discovery] = game.player(p1).cards_in(HAND).exactly::<1>(COASTAL_DISCOVERY)?;
    game.play([p1.cast(discovery).decline()])?;
    assert_eq!(
        game.last_rejection(),
        None,
        "702.113b: no land controlled, so no target is chosen: {:?}",
        game.last_rejection()
    );
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.pass_priority()?;
    game.player(p1).cards_in(HAND).exactly::<2>(GRIZZLY_BEARS)?;
    assert_eq!(game.mana_pool(p1), mana![]);
    Ok(())
}

use crate::HAND;
use crate::cards;
use crate::counters;
use crate::keywords;
use crate::mana;
use crate::rules;
use crate::testing::*;
use crate::{BATTLEFIELD, GRAVEYARD, PLUS_ONE_PLUS_ONE};
use bevy::ecs::system::RunSystemOnce;

#[test]
fn casting_coastal_discovery_for_its_awaken_cost_puts_counters_on_a_land_and_makes_it_a_creature()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([FOREST]).hand([COASTAL_DISCOVERY, GIANT_GROWTH]).mana_pool(mana![5, U, G]),
        P2,
    ]);
    let [discovery] = game.player(p1).cards_in(HAND).exactly::<1>(COASTAL_DISCOVERY)?;
    let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
    let [growth] = game.player(p1).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;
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
    game.expect([P1.hand([GRIZZLY_BEARS; 2]).battlefield([FOREST]).mana_pool(mana![])])?;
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
    game.expect([P1.hand([GRIZZLY_BEARS; 2]).mana_pool(mana![])])?;
    Ok(())
}

#[test]
fn awakening_of_vitu_ghazi_makes_the_land_a_legendary_elemental_creature() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([FOREST]).hand([AWAKENING_OF_VITU_GHAZI]).mana_pool(mana![3, G, G]),
        P2,
    ]);
    let [awakening] = game.player(p1).cards_in(HAND).exactly::<1>(AWAKENING_OF_VITU_GHAZI)?;
    let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
    game.play([
        p1.cast(awakening).targeting(forest).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.pass_priority()?;
    assert_eq!(
        game.pt(forest),
        Some(crate::pt!(9, 9)),
        "205.1b: a legendary 0/0 Elemental creature with nine +1/+1 counters is 9/9"
    );
    game.app
        .world_mut()
        .run_system_once(move |answers: rules::Rules| {
            let characteristics = answers.characteristics(*forest, false);
            assert!(
                characteristics.supertypes.contains(&cards::Supertype::Legendary),
                "205.1: the land gains the Legendary supertype"
            );
            assert!(characteristics.types.contains(&cards::CardType::Land));
            assert!(characteristics.types.contains(&cards::CardType::Creature));
            assert!(
                characteristics.subtypes.contains(vocabulary::prelude::ELEMENTAL),
                "205.1b: the Elemental creature type replaces any existing creature types"
            );
        })
        .unwrap();
    Ok(())
}
#[test]
#[ignore = "needs name-changing effects: the card's \"with haste named Vitu-Ghazi\" is not modelled, so two differently named awakened lands never share a name and the legend rule (704.5j) never asks"]
fn two_awakened_lands_share_the_name_and_the_legend_rule_applies() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([FOREST, MOUNTAIN])
            .hand([AWAKENING_OF_VITU_GHAZI, AWAKENING_OF_VITU_GHAZI])
            .mana_pool(mana![6, G, G, G, G]),
        P2,
    ]);
    let [awakening_1, awakening_2] =
        game.player(p1).cards_in(HAND).exactly::<2>(AWAKENING_OF_VITU_GHAZI)?;
    let [forest_1] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
    let [mountain] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MOUNTAIN)?;
    game.play([
        p1.cast(awakening_1).targeting(forest_1).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([
        p1.cast(awakening_2).targeting(mountain).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([p1.keep_legendary(forest_1)])?;
    assert!(game.card(forest_1).is_in(BATTLEFIELD).of(p1));
    assert!(game.moved(mountain).to(GRAVEYARD).of(p1));
    Ok(())
}
#[test]
fn always_watching_applies_to_an_awakened_land() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([ALWAYS_WATCHING, FOREST]).hand([COASTAL_DISCOVERY]).mana_pool(mana![5, U]),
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
    assert_eq!(
        game.pt(forest),
        Some(crate::pt!(5, 5)),
        "611.3a/613.1d: Always Watching sees the land's current creature type: 4 counters + 1/+1"
    );
    game.app
        .world_mut()
        .run_system_once(move |answers: rules::Rules| {
            assert!(
                answers
                    .characteristics(*forest, false)
                    .keywords
                    .iter()
                    .any(|keyword| keyword.id == keywords::vigilance().id),
                "611.3a: an awakened land gains vigilance from Always Watching"
            );
        })
        .unwrap();
    Ok(())
}

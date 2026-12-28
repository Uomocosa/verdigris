use crate::BATTLEFIELD;
use crate::HAND;
use crate::actions;
use crate::cards;
use crate::datalog;
use crate::events;
use crate::mana;
use crate::rules;
use crate::testing::*;
use crate::turns;

#[test]
fn a_creature_with_haste_can_attack_the_turn_it_entered() -> TestResult {
    use crate::HAND;
    use crate::mana;

    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([RAGING_GOBLIN, WALKING_CORPSE]).mana_pool(mana![1, R, B]),
        P2,
    ]);
    let [goblin] = game.player(p1).cards_in(HAND).exactly::<1>(RAGING_GOBLIN)?;
    let [corpse] = game.player(p1).cards_in(HAND).exactly::<1>(WALKING_CORPSE)?;
    game.play([p1.cast(goblin).pass_priority(), p2.pass_priority()])?;
    game.play([p1.cast(corpse).pass_priority(), p2.pass_priority()])?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
    ])?;

    let [goblin_on_battlefield] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RAGING_GOBLIN)?;
    let [corpse_on_battlefield] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WALKING_CORPSE)?;
    game.act(
        p1,
        actions::Action::DeclareAttackers(vec![
            goblin_on_battlefield.into(),
            corpse_on_battlefield.into(),
        ]),
    )?;

    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotAttack {
            attackers: vec![goblin_on_battlefield.into(), corpse_on_battlefield.into()],
            why: vec![actions::DeclarationWhy {
                creature: Some(corpse_on_battlefield.into()),
                why: rules::Why::Restriction(events::attack::SUMMONING_SICK),
            }],
        })
    );
    assert!(!game.is_attacking(goblin_on_battlefield));
    assert!(!game.is_attacking(corpse_on_battlefield));

    game.act(
        p1,
        actions::Action::DeclareAttackers(vec![goblin_on_battlefield.into()]),
    )?;

    assert!(game.moved(goblin).to(BATTLEFIELD).of(p1));
    assert!(game.is_attacking(goblin_on_battlefield));
    assert!(!game.is_attacking(corpse_on_battlefield));
    assert_eq!(game.rejection_count(), 1);
    Ok(())
}

#[test]
fn a_static_haste_grant_allows_attacking_the_turn_it_entered() -> TestResult {
    use crate::HAND;
    use crate::mana;

    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([TEST_HASTY_BANNER]).hand([WALKING_CORPSE]).mana_pool(mana![1, B]),
        P2,
    ]);
    let [corpse] = game.player(p1).cards_in(HAND).exactly::<1>(WALKING_CORPSE)?;
    game.play([p1.cast(corpse).pass_priority(), p2.pass_priority()])?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
    ])?;

    let [corpse_on_battlefield] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WALKING_CORPSE)?;
    game.act(
        p1,
        actions::Action::DeclareAttackers(vec![corpse_on_battlefield.into()]),
    )?;

    assert!(game.moved(corpse).to(BATTLEFIELD).of(p1));
    assert!(game.is_attacking(corpse_on_battlefield));
    assert_eq!(game.last_rejection(), None);
    Ok(())
}

#[test]
fn a_static_attack_as_though_it_had_haste_allows_a_new_creature_to_attack() -> TestResult {
    use bevy::ecs::system::RunSystemOnce;

    use crate::HAND;
    use crate::keywords;
    use crate::mana;

    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([TEST_BATTLE_FERVOR]).hand([WALKING_CORPSE]).mana_pool(mana![1, B]),
        P2,
    ]);
    let [corpse] = game.player(p1).cards_in(HAND).exactly::<1>(WALKING_CORPSE)?;
    game.play([p1.cast(corpse).pass_priority(), p2.pass_priority()])?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
    ])?;

    let [corpse_on_battlefield] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WALKING_CORPSE)?;
    game.act(
        p1,
        actions::Action::DeclareAttackers(vec![corpse_on_battlefield.into()]),
    )?;

    assert!(game.moved(corpse).to(BATTLEFIELD).of(p1));
    assert!(game.is_attacking(corpse_on_battlefield));
    assert_eq!(game.last_rejection(), None);
    game.app
        .world_mut()
        .run_system_once(move |answers: datalog::Answers| {
            assert!(
                !answers
                    .rules
                    .characteristics(corpse_on_battlefield.into(), false)
                    .keywords
                    .contains(&keywords::haste())
            );
        })
        .unwrap();
    Ok(())
}

#[test]
fn haste_lets_a_summoning_sick_creature_activate_its_tap_ability() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([TEST_HASTY_BANNER]).hand([DISOWNED_ANCESTOR]).mana_pool(mana![2, B, B]),
        P2,
    ]);
    let [ancestor] = game.player(p1).cards_in(HAND).exactly::<1>(DISOWNED_ANCESTOR)?;

    game.play([p1.cast(ancestor).pass_priority(), p2.pass_priority()])?;
    let [ancestor] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DISOWNED_ANCESTOR)?;
    assert!(game.has::<cards::SummoningSick>(ancestor));

    game.play([p1.activate_ability(ancestor.activated_ability())])?;

    assert!(game.last_rejection().is_none());
    assert!(game.is_tapped(ancestor));
    assert!(game.stack().has_trigger(DISOWNED_ANCESTOR.trigger()));
    Ok(())
}

#[test]
fn haste_lets_a_summoning_sick_hateflayer_untap_and_activate() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([TEST_HASTY_BANNER]).hand([HATEFLAYER]).mana_pool(mana![7, R, R, R]),
        P2.battlefield([IMPOSING_SOVEREIGN, GRIZZLY_BEARS]),
    ]);
    let [hateflayer] = game.player(p1).cards_in(HAND).exactly::<1>(HATEFLAYER)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

    game.play([p1.cast(hateflayer).pass_priority(), p2.pass_priority()])?;
    let [hateflayer] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HATEFLAYER)?;
    assert!(game.is_tapped(hateflayer));
    assert!(game.has::<cards::SummoningSick>(hateflayer));

    game.play([p1.activate_ability(hateflayer.activated_ability()).targeting(bears)])?;

    assert!(game.last_rejection().is_none());
    assert!(!game.is_tapped(hateflayer));
    assert!(game.stack().has_trigger(HATEFLAYER.trigger()));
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

    game.play([p1.activate_ability(elf.mana_ability(cards::ManaType::from(cards::Color::Green)))])?;

    assert!(game.last_rejection().is_none());
    assert_eq!(game.mana_pool(p1), mana![G]);
    assert!(game.is_tapped(elf));
    Ok(())
}

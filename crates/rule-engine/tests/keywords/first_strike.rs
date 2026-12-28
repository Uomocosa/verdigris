use crate::HAND;
use crate::cards;
use crate::mana;
use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, GRAVEYARD};

#[test]
fn a_creature_given_first_strike_by_an_instant_deals_damage_only_in_the_first_step() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS, MOUNTAIN])
            .hand([TEST_FIRST_STRIKE_GRANT])
            .mana_pool(mana![R]),
        P2.battlefield([GRIZZLY_BEARS]),
    ]);
    let [attacker] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [mountain] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MOUNTAIN)?;
    let [blocker] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [grant] = game.player(p1).cards_in(HAND).exactly::<1>(TEST_FIRST_STRIKE_GRANT)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([attacker]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareBlockers),
        p2.pass_to(turns::Step::DeclareBlockers),
        p1.pass_priority(),
        p2.declare_blockers([(blocker, attacker)]),
    ])?;
    game.play([
        p2.pass_priority(),
        p1.activate_ability(mountain.ability()).cast(grant).targeting(attacker).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;

    assert_eq!(game.turn().step, turns::Step::SecondCombatDamage);
    assert!(game.moved(blocker).to(GRAVEYARD).of(p2));
    assert!(game.card(attacker).is_in(BATTLEFIELD).of(p1));
    assert_eq!(game.life(p2), 20);

    game.play([p1.pass_priority(), p2.pass_priority()])?;

    assert_eq!(game.turn().step, turns::Step::EndOfCombat);
    assert!(game.card(attacker).is_in(BATTLEFIELD).of(p1));
    assert_eq!(game.life(p2), 20);
    Ok(())
}

#[test]
fn a_creature_given_first_strike_after_the_first_combat_damage_step_deals_damage_in_the_second()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([FENCING_ACE, GRIZZLY_BEARS, MOUNTAIN]).hand([TEST_FIRST_STRIKE_GRANT]),
        P2,
    ]);
    let [ace] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FENCING_ACE)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [mountain] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MOUNTAIN)?;
    let [grant] = game.player(p1).cards_in(HAND).exactly::<1>(TEST_FIRST_STRIKE_GRANT)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([ace, bears]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p1.activate_ability(mountain.ability()).cast(grant).targeting(bears),
    ])?;

    assert_eq!(game.turn().step, turns::Step::CombatDamage);
    assert_eq!(game.life(p2), 19);

    game.play([
        p1.pass_priority(),
        p2.pass_priority(),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;

    assert_eq!(game.turn().step, turns::Step::SecondCombatDamage);
    assert_eq!(game.life(p2), 19);

    game.play([p1.pass_priority(), p2.pass_priority()])?;

    assert_eq!(game.turn().step, turns::Step::EndOfCombat);
    assert_eq!(game.life(p2), 16);
    Ok(())
}

#[test]
fn a_creature_that_loses_first_strike_after_the_first_combat_damage_step_deals_no_damage_in_the_second()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([TEST_FIRST_STRIKE_LORD, GRIZZLY_BEARS]),
        P2.battlefield([TUNDRA]).hand([DEMYSTIFY]),
    ]);
    let [lord] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_FIRST_STRIKE_LORD)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [tundra] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(TUNDRA)?;
    let [demystify] = game.player(p2).cards_in(HAND).exactly::<1>(DEMYSTIFY)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([bears]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p1.pass_priority(),
        p2.activate_ability(tundra.mana_ability(cards::ManaType::from(cards::Color::White)))
            .cast(demystify)
            .targeting(lord),
    ])?;

    assert_eq!(game.life(p2), 18);

    game.play([
        p2.pass_priority(),
        p1.pass_priority(),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;

    assert_eq!(game.turn().step, turns::Step::SecondCombatDamage);
    assert!(game.moved(lord).to(GRAVEYARD).of(p1));
    assert_eq!(game.life(p2), 18);

    game.play([p1.pass_priority(), p2.pass_priority()])?;

    assert_eq!(game.turn().step, turns::Step::EndOfCombat);
    assert_eq!(game.life(p2), 18);
    Ok(())
}

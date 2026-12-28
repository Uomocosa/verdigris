use crate::cards;
use crate::counters;
use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, HAND, PLUS_ONE_PLUS_ONE, RENOWNED};

#[test]
fn renown_puts_one_counter_on_a_creature_dealing_combat_damage_to_a_player_once() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([TOPAN_FREEBLADE, TUNDRA]).hand([UNSUMMON]),
        P2,
    ]);
    let [freeblade] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TOPAN_FREEBLADE)?;
    let [tundra] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TUNDRA)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([freeblade]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p1.pass_priority(),
    ])?;
    assert!(game.trigger_sources().contains(&freeblade.into()));
    game.play([p2.pass_priority()])?;
    assert_eq!(
        game.get::<counters::Counters>(freeblade).map(|held| held.get(PLUS_ONE_PLUS_ONE)),
        Some(1)
    );
    assert!(game.get::<cards::Designations>(freeblade).is_some_and(|held| held.contains(RENOWNED)));

    game.play([p1.end_turn(), p2.end_turn()])?;
    game.play([p2.end_turn(), p1.end_turn()])?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([freeblade]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;
    assert_eq!(game.life(p2), 15);
    assert_eq!(
        game.get::<counters::Counters>(freeblade).map(|held| held.get(PLUS_ONE_PLUS_ONE)),
        Some(1)
    );
    assert!(!game.trigger_sources().contains(&freeblade.into()));

    let [unsummon] = game.player(p1).cards_in(HAND).exactly::<1>(UNSUMMON)?;
    game.play([
        p1.activate_ability(tundra.mana_ability(cards::ManaType::from(cards::Color::Blue)))
            .cast(unsummon)
            .targeting(freeblade)
            .pass_priority(),
        p2.pass_priority(),
    ])?;
    assert!(game.moved(freeblade).to(HAND).of(p1));
    assert!(game.get::<cards::Designations>(freeblade).is_none());
    Ok(())
}

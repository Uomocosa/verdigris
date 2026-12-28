use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, GRAVEYARD};

#[test]
fn a_double_striker_deals_damage_in_both_combat_damage_steps() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([FENCING_ACE]),
        P2.battlefield([GRIZZLY_BEARS]),
    ]);
    let [ace] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FENCING_ACE)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([ace]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareBlockers),
        p2.pass_to(turns::Step::DeclareBlockers),
        p1.pass_priority(),
        p2.declare_blockers([(bears, ace)]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;

    assert_eq!(game.damage(bears), 1);
    assert!(game.card(ace).is_in(BATTLEFIELD).of(p1));
    assert_eq!(game.turn().step, turns::Step::SecondCombatDamage);

    game.play([p1.pass_priority(), p2.pass_priority()])?;

    assert!(game.moved(ace).to(GRAVEYARD).of(p1));
    assert!(game.moved(bears).to(GRAVEYARD).of(p2));
    assert_eq!(game.turn().step, turns::Step::EndOfCombat);
    Ok(())
}

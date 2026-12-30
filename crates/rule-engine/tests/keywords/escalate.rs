use crate::actions;
use crate::cost;
use crate::mana;
use crate::stack;
use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, GRAVEYARD, HAND};
use magic_vocabulary::terms;

#[test]
fn borrowed_hostility_with_one_mode_costs_only_red_and_gets_plus_three_power() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([BORROWED_HOSTILITY]).mana_pool(mana![R]),
        P2.battlefield([GRIZZLY_BEARS]),
    ]);
    let [hostility] = game.player(p1).cards_in(HAND).exactly::<1>(BORROWED_HOSTILITY)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([
        p1.cast(hostility).choose_modes(&[0]).targeting(bears).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.tick();
    assert_eq!(game.pt(bears), Some(crate::pt!(5, 2)));
    assert_eq!(game.mana_pool(p1), mana![]);
    assert!(game.moved(hostility).to(GRAVEYARD).of(p1));
    Ok(())
}

#[test]
fn borrowed_hostility_with_both_modes_costs_escalate_and_grants_first_strike() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS]).hand([BORROWED_HOSTILITY]).mana_pool(mana![3, R]),
        P2.battlefield([GRIZZLY_BEARS]),
    ]);
    let [hostility] = game.player(p1).cards_in(HAND).exactly::<1>(BORROWED_HOSTILITY)?;
    let [attacker] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [blocker] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(hostility).choose_modes(&[0, 1])])?;
    let [on_stack] = game.stack().exactly::<1>(BORROWED_HOSTILITY)?;
    let additional = game
        .get::<stack::CastWithAdditionalCosts>(on_stack)
        .expect("702.120a: choosing a second mode records the escalate cost as paid");
    assert_eq!(
        additional.paid,
        vec![(terms::KeywordId("702.120a/escalate"), 0)]
    );
    assert_eq!(additional.mana, cost![3]);
    game.play([
        TestPlayerActions::of(p1).targeting(attacker).targeting(attacker).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.tick();
    assert_eq!(game.pt(attacker), Some(crate::pt!(5, 2)));
    assert_eq!(game.mana_pool(p1), mana![]);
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
    game.pass_priority_all()?;
    game.tick();
    assert!(
        game.moved(blocker).to(GRAVEYARD).of(p2),
        "702.7b/702.120a: first strike lets the attacker kill the blocker before it deals damage"
    );
    assert!(game.card(attacker).is_in(BATTLEFIELD).of(p1));
    assert_eq!(game.life(p2), 20);
    Ok(())
}

#[test]
fn borrowed_hostility_with_both_modes_without_mana_to_pay_returns_the_cast() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([BORROWED_HOSTILITY]).mana_pool(mana![R]),
        P2.battlefield([GRIZZLY_BEARS]),
    ]);
    let [hostility] = game.player(p1).cards_in(HAND).exactly::<1>(BORROWED_HOSTILITY)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let err = game
        .play([p1.cast(hostility).choose_modes(&[0, 1]).targeting(bears).targeting(bears)])
        .unwrap_err();
    let [back] = game.player(p1).cards_in(HAND).exactly::<1>(BORROWED_HOSTILITY)?;
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotPay { spell: back.into() }),
        "601.2h/732.1: a cast whose escalate cost cannot be paid is returned whole"
    );
    assert!(game.card(back).is_in(HAND).of(p1));
    assert_eq!(game.mana_pool(p1), mana![R]);
    assert_eq!(game.pt(bears), Some(crate::pt!(2, 2)));
    game.play([
        p1.cast(back).choose_modes(&[0]).targeting(bears).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.tick();
    assert_eq!(game.pt(bears), Some(crate::pt!(5, 2)));
    assert_eq!(game.mana_pool(p1), mana![]);
    Ok(())
}

#[test]
fn collective_resistance_with_three_modes_pays_escalate_twice() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS])
            .hand([COLLECTIVE_RESISTANCE, MURDER])
            .mana_pool(mana![2, G, G, G, B, B]),
        P2.battlefield([DARKSTEEL_MYR, HIGH_GROUND]),
    ]);
    let [resistance] = game.player(p1).cards_in(HAND).exactly::<1>(COLLECTIVE_RESISTANCE)?;
    let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [splitter] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(DARKSTEEL_MYR)?;
    let [ground] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(HIGH_GROUND)?;
    game.play([p1.cast(resistance).choose_modes(&[0, 1, 2])])?;
    let [on_stack] = game.stack().exactly::<1>(COLLECTIVE_RESISTANCE)?;
    let additional = game
        .get::<stack::CastWithAdditionalCosts>(on_stack)
        .expect("702.120a: three modes record the escalate cost as paid twice");
    assert_eq!(
        additional.paid,
        vec![
            (terms::KeywordId("702.120a/escalate"), 0),
            (terms::KeywordId("702.120a/escalate"), 0),
        ]
    );
    assert_eq!(additional.mana, cost![G, G]);
    game.play([
        TestPlayerActions::of(p1)
            .targeting(splitter)
            .targeting(ground)
            .targeting(bears)
            .pass_priority(),
        p2.pass_priority(),
    ])?;
    game.tick();
    assert!(
        game.card(splitter).is_in(BATTLEFIELD).of(p2),
        "702.120a/702.9b: Darksteel Myr is indestructible, so the first mode's destroy does nothing to it"
    );
    assert!(game.moved(ground).to(GRAVEYARD).of(p2));
    assert!(game.card(bears).is_in(BATTLEFIELD).of(p1));
    assert_eq!(game.mana_pool(p1), mana![1, B, B]);
    game.play([
        p1.cast(murder).targeting(bears).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.tick();
    assert!(
        game.card(bears).is_in(BATTLEFIELD).of(p1),
        "702.120a/702.9b: the third mode's indestructible stops Murder"
    );
    assert_eq!(game.mana_pool(p1), mana![]);
    Ok(())
}

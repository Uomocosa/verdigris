use crate::BATTLEFIELD;
use crate::cards;
use crate::testing::*;
use crate::turns;

#[test]
fn myriad_creates_a_tapped_and_attacking_copy_for_each_other_opponent_exiled_at_end_of_combat()
-> TestResult {
    let (mut game, [p1, p2, p3]) = MockGame::new([P1.battlefield([WYRMS_CROSSING_PATROL]), P2, P3]);
    let [patrol] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WYRMS_CROSSING_PATROL)?;
    game.play([
        p1.pass_to(turns::Step::BeginningOfCombat),
        p2.pass_to(turns::Step::BeginningOfCombat),
        p3.pass_to(turns::Step::BeginningOfCombat),
    ])?;
    game.play([p1.choose_defending_player(p2)])?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p3.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([patrol]),
    ])?;
    game.play([
        p1.pass_priority(),
        p2.pass_priority(),
        p3.pass_priority(),
        p1.accept(),
        p1.pass_priority(),
        p2.pass_priority(),
        p3.pass_priority(),
    ])?;
    let copies = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(WYRMS_CROSSING_PATROL)?;
    let token = copies
        .iter()
        .find(|copy| game.has::<cards::Token>(**copy))
        .copied()
        .expect("one of the copies is the myriad token");
    assert!(game.is_tapped(token), "702.116a: the token is tapped");
    assert!(game.is_attacking(token), "702.116a: the token is attacking");
    assert_eq!(
        game.get::<cards::Attacking>(token).map(|attacking| *attacking),
        Some(p3.id),
        "702.116a: the token attacks the opponent other than the defending player"
    );
    assert_eq!(
        game.get::<cards::Attacking>(patrol).map(|attacking| *attacking),
        Some(p2.id),
        "the declared attacker attacks the defending player"
    );
    game.play([
        p1.pass_to(turns::Step::EndOfCombat),
        p2.pass_to(turns::Step::EndOfCombat),
        p3.pass_to(turns::Step::EndOfCombat),
    ])?;
    game.pass_priority_all()?;
    game.pass_priority_all()?;
    let surviving = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WYRMS_CROSSING_PATROL)?;
    assert_eq!(
        surviving[0], patrol,
        "702.116a: the token is exiled at end of combat"
    );
    Ok(())
}

#[test]
fn myriad_asks_once_per_opponent_other_than_the_defending_player() -> TestResult {
    let (mut game, [p1, p2, p3, p4]) =
        MockGame::new([P1.battlefield([WYRMS_CROSSING_PATROL]), P2, P3, P4]);
    let [patrol] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WYRMS_CROSSING_PATROL)?;
    game.play([
        p1.pass_to(turns::Step::BeginningOfCombat),
        p2.pass_to(turns::Step::BeginningOfCombat),
        p3.pass_to(turns::Step::BeginningOfCombat),
        p4.pass_to(turns::Step::BeginningOfCombat),
    ])?;
    game.play([p1.choose_defending_player(p2)])?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p3.pass_to(turns::Step::DeclareAttackers),
        p4.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([patrol]),
    ])?;
    game.play([
        p1.pass_priority(),
        p2.pass_priority(),
        p3.pass_priority(),
        p4.pass_priority(),
        p1.accept(),
        p1.decline(),
        p1.pass_priority(),
        p2.pass_priority(),
        p3.pass_priority(),
        p4.pass_priority(),
    ])?;
    let copies = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(WYRMS_CROSSING_PATROL)?;
    let token = copies
        .iter()
        .find(|copy| game.has::<cards::Token>(**copy))
        .copied()
        .expect("one of the copies is the myriad token");
    assert!(game.is_tapped(token), "702.116a: the token is tapped");
    assert_eq!(
        game.get::<cards::Attacking>(token).map(|attacking| *attacking),
        Some(p3.id),
        "702.116a: accepting the first choice creates a token attacking that opponent"
    );
    game.play([
        p1.pass_to(turns::Step::EndOfCombat),
        p2.pass_to(turns::Step::EndOfCombat),
        p3.pass_to(turns::Step::EndOfCombat),
        p4.pass_to(turns::Step::EndOfCombat),
    ])?;
    game.pass_priority_all()?;
    game.pass_priority_all()?;
    let surviving = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WYRMS_CROSSING_PATROL)?;
    assert_eq!(
        surviving[0], patrol,
        "702.116a: the token is exiled at end of combat"
    );
    Ok(())
}

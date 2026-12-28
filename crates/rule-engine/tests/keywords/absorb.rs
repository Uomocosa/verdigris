use crate::BATTLEFIELD;
use crate::HAND;
use crate::actions;
use crate::mana;
use crate::testing::*;
use crate::turns;

#[test]
fn absorb_prevents_one_damage_from_each_source() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::builder().turn(1, turns::Step::PrecombatMain).players([
        P1.battlefield([LYMPH_SLIVER]),
        P2.active().hand([LIGHTNING_BOLT, GUT_SHOT]).mana_pool(mana![R, R]),
    ]);
    let [sliver] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LYMPH_SLIVER)?;
    let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
    let [gut_shot] = game.player(p2).cards_in(HAND).exactly::<1>(GUT_SHOT)?;

    game.play([
        p2.cast(bolt).targeting(sliver).pass_priority(),
        p1.pass_priority(),
    ])?;
    game.tick();
    assert_eq!(game.damage(sliver), 2);

    game.play([
        p2.cast(gut_shot).targeting(sliver).choose_number(0).pass_priority(),
        p1.pass_priority(),
    ])?;
    game.tick();
    assert_eq!(game.damage(sliver), 2);

    let (mut game, [p1, p2]) = MockGame::builder().turn(1, turns::Step::PrecombatMain).players([
        P1.battlefield([LYMPH_SLIVER, LYMPH_SLIVER]),
        P2.active().hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
    ]);
    let [sliver, _other] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(LYMPH_SLIVER)?;
    let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
    game.play([
        p2.cast(bolt).targeting(sliver).pass_priority(),
        p1.pass_priority(),
    ])?;
    game.tick();
    assert!(
        matches!(game.pending_choice(), Some(actions::Choice::Replacement(_))),
        "616.1: the controller chooses which absorb applies first"
    );
    game.play([p1.choose_replacement(0)])?;
    for _ in 0..6 {
        game.tick();
    }
    assert_eq!(
        game.damage(sliver),
        1,
        "702.64c: each instance of absorb applies"
    );
    Ok(())
}

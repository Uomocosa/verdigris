use crate::cards;
use crate::mana;
use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, GRAVEYARD, HAND};

#[test]
fn ministrant_of_obligation_creates_two_spirit_tokens_when_it_dies() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
        P1.battlefield([MINISTRANT_OF_OBLIGATION]),
        P2.active().hand([MURDER]).mana_pool(mana![B, B, B]),
    ]);
    let [ministrant] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MINISTRANT_OF_OBLIGATION)?;
    let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
    game.play([
        p2.cast(murder).targeting(ministrant).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(game.moved(ministrant).to(GRAVEYARD).of(p1));
    game.play([p2.pass_priority(), p1.pass_priority()])?;
    assert_eq!(
        game.player(p1).cards_in(BATTLEFIELD).matching(SPIRIT_TOKEN).len(),
        2
    );
    let [spirit, _] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(SPIRIT_TOKEN)?;
    assert!(game.has::<cards::Token>(spirit));
    Ok(())
}

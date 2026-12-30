use crate::mana;
use crate::testing::*;
use crate::{BATTLEFIELD, GRAVEYARD, HAND};

#[test]
fn cyclonic_rift_cast_for_overload_returns_each_opponent_nonland_permanent() -> TestResult {
    let overload = magic_vocabulary::terms::CastForm::Alternative(
        magic_vocabulary::terms::KeywordId("702.96a/overload"),
        0,
    );
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([CYCLONIC_RIFT]).mana_pool(mana![6, U]).battlefield([GRIZZLY_BEARS]),
        P2.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS, FOREST]),
    ]);
    let [rift] = game.player(p1).cards_in(HAND).exactly::<1>(CYCLONIC_RIFT)?;
    let [own_bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [bears_1, bears_2] = game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
    let [forest] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
    game.play([p1.cast_in_form(rift, overload).end_turn(), p2.end_turn()])?;
    assert!(game.moved(bears_1).to(HAND).of(p2));
    assert!(game.moved(bears_2).to(HAND).of(p2));
    assert!(game.card(own_bears).is_in(BATTLEFIELD).of(p1));
    assert!(game.card(forest).is_in(BATTLEFIELD).of(p2));
    assert!(game.moved(rift).to(GRAVEYARD).of(p1));
    Ok(())
}

use crate::mana;
use crate::testing::*;
use crate::{BATTLEFIELD, GRAVEYARD, HAND};

#[test]
fn path_of_peril_cast_for_cleave_destroys_all_creatures() -> TestResult {
    let cleave = magic_vocabulary::terms::CastForm::Alternative(
        magic_vocabulary::terms::KeywordId("702.148a/cleave"),
        0,
    );
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([PATH_OF_PERIL]).mana_pool(mana![4, W, B]),
        P2.battlefield([GRIZZLY_BEARS, GIANT_SPIDER]),
    ]);
    let [path] = game.player(p1).cards_in(HAND).exactly::<1>(PATH_OF_PERIL)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [spider] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GIANT_SPIDER)?;
    game.play([p1.cast_in_form(path, cleave).end_turn(), p2.end_turn()])?;
    assert!(game.moved(bears).to(GRAVEYARD).of(p2));
    assert!(game.moved(spider).to(GRAVEYARD).of(p2));
    assert!(game.moved(path).to(GRAVEYARD).of(p1));
    Ok(())
}

#[test]
fn fierce_retribution_cast_for_cleave_destroys_a_nonattacking_creature() -> TestResult {
    let cleave = magic_vocabulary::terms::CastForm::Alternative(
        magic_vocabulary::terms::KeywordId("702.148a/cleave"),
        0,
    );
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([FIERCE_RETRIBUTION]).mana_pool(mana![5, W]),
        P2.battlefield([GRIZZLY_BEARS]),
    ]);
    let [fierce] = game.player(p1).cards_in(HAND).exactly::<1>(FIERCE_RETRIBUTION)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([
        p1.cast_in_form(fierce, cleave).targeting(bears).end_turn(),
        p2.end_turn(),
    ])?;
    assert!(game.moved(bears).to(GRAVEYARD).of(p2));
    assert!(game.moved(fierce).to(GRAVEYARD).of(p1));
    Ok(())
}

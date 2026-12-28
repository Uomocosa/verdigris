use crate::HAND;
use crate::mana;
use crate::stack;
use crate::testing::*;
use vocabulary::terms;

#[test]
fn casting_in_the_warp_form_pays_warp_without_being_asked_again() -> TestResult {
    let (mut game, [p1, ..]) = MockGame::new([P1.hand([BYGONE_COLOSSUS]).mana_pool(mana![12]), P2]);
    let [colossus] = game.player(p1).cards_in(HAND).exactly::<1>(BYGONE_COLOSSUS)?;
    game.play([p1.cast_in_form(
        colossus,
        terms::CastForm::Alternative(terms::KeywordId("702.185a/warp"), 0),
    )])?;
    assert!(
        game.pending_choice().is_none(),
        "601.2b: the announced warp form is not re-asked"
    );
    assert_eq!(
        game.mana_pool(p1),
        mana![9],
        "the {{3}} warp cost, not the {{9}} mana cost"
    );
    let [on_stack] = game.stack().exactly::<1>(BYGONE_COLOSSUS)?;
    let alternative = game
        .app
        .world()
        .get::<stack::CastWithAlternativeCost>(*on_stack)
        .cloned()
        .expect("warp cast should be marked with its alternative cost");
    assert_eq!(alternative.id, terms::KeywordId("702.185a/warp"));
    assert_eq!(alternative.from, Some(terms::ZoneName::Hand));
    Ok(())
}

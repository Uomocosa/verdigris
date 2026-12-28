use crate::HAND;
use crate::LIBRARY;
use crate::actions;
use crate::mana;
use crate::testing::*;

#[test]
fn partner_with_enters_target_player_may_search_for_the_named_card() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([LEY_WEAVER, LEY_WEAVER]).library([GRIZZLY_BEARS]).mana_pool(mana![8, G, G]),
        P2.library([LORE_WEAVER, GRIZZLY_BEARS]),
    ]);
    let [ley_weaver_1, ley_weaver_2] = game.player(p1).cards_in(HAND).exactly::<2>(LEY_WEAVER)?;
    let [lore_weaver] = game.player(p2).cards_in(LIBRARY).exactly::<1>(LORE_WEAVER)?;

    game.play([p1.cast(ley_weaver_1).pass_priority(), p2.pass_priority()])?;
    game.act(p1, actions::Action::Choose(vec![*p2.id]))?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(
        matches!(game.pending_choice(), Some(actions::Choice::Pick(pick)) if pick.id == crate::MAY && pick.player == p2.id),
        "702.124i: target player may search their library — the may is offered to the target player"
    );
    game.play([p2.decline()])?;
    game.tick();

    assert!(
        game.player(p2).cards_in(LIBRARY).has(LORE_WEAVER),
        "702.124i: declining means no search, so Lore Weaver stays in the target player's library"
    );
    assert!(
        !game.player(p2).cards_in(HAND).has(LORE_WEAVER),
        "702.124i: declining puts nothing into the target player's hand"
    );
    assert!(
        game.did_rows::<crate::events::Shuffle>().is_empty(),
        "702.124i: declining means no shuffle"
    );
    assert!(
        game.pending_choice().is_none(),
        "702.124i: declining leaves no search open"
    );

    game.play([p1.cast(ley_weaver_2).pass_priority(), p2.pass_priority()])?;
    game.act(p1, actions::Action::Choose(vec![*p2.id]))?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(
        matches!(game.pending_choice(), Some(actions::Choice::Pick(pick)) if pick.id == crate::MAY && pick.player == p2.id),
        "702.124i: target player may search their library — the may is offered to the target player"
    );
    game.play([p2.accept()])?;
    game.play([p2.choose([lore_weaver])])?;
    game.tick();

    assert!(
        game.player(p2).cards_in(HAND).has(LORE_WEAVER),
        "702.124i: target player may search their library for a card named Lore Weaver and put it into their hand"
    );
    assert!(
        !game.player(p1).cards_in(HAND).has(LORE_WEAVER),
        "702.124i: the searched-for card goes to the target player's hand, not the controller's"
    );
    assert!(
        !game.did_rows::<crate::events::Shuffle>().is_empty(),
        "702.124i: accepting shuffles the searching player's library"
    );
    Ok(())
}

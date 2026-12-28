use crate::HAND;
use crate::actions;
use crate::mana;
use crate::stack;
use crate::testing::*;
use vocabulary::terms;

#[test]
fn casting_skewer_the_critics_for_its_spectacle_cost_after_an_opponent_lost_life() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([LIGHTNING_BOLT, SKEWER_THE_CRITICS]).mana_pool(mana![R, R]),
        P2,
    ]);
    let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
    let [skewer] = game.player(p1).cards_in(HAND).exactly::<1>(SKEWER_THE_CRITICS)?;
    game.play([
        p1.cast(bolt).targeting(p2).pass_priority(),
        p2.pass_priority(),
    ])?;
    assert_eq!(game.life(p2), 17);
    game.assert_legal_actions_agree()?;
    game.play([p1.cast_in_form(
        skewer,
        terms::CastForm::Alternative(terms::KeywordId("702.137a/spectacle"), 0),
    )])?;
    let [on_stack] = game.stack().exactly::<1>(SKEWER_THE_CRITICS)?;
    let alternative = game
        .app
        .world()
        .get::<stack::CastWithAlternativeCost>(*on_stack)
        .cloned()
        .expect("spectacle cast should be marked with its alternative cost");
    assert_eq!(alternative.id, terms::KeywordId("702.137a/spectacle"));
    game.play([
        TestPlayerActions::of(p1).targeting(p2).pass_priority(),
        p2.pass_priority(),
    ])?;
    assert_eq!(game.life(p2), 14);
    assert_eq!(
        game.mana_pool(p1),
        mana![],
        "bolt {{R}} plus the {{R}} spectacle cost, not {{2}}{{R}}, spent the pool"
    );
    Ok(())
}

#[test]
fn casting_skewer_the_critics_for_its_mana_cost_when_no_opponent_lost_life() -> TestResult {
    let (mut game, [p1, p2]) =
        MockGame::new([P1.hand([SKEWER_THE_CRITICS]).mana_pool(mana![2, R]), P2]);
    let [skewer] = game.player(p1).cards_in(HAND).exactly::<1>(SKEWER_THE_CRITICS)?;
    game.assert_legal_actions_agree()?;
    let err = game
        .play([p1.cast_in_form(
            skewer,
            terms::CastForm::Alternative(terms::KeywordId("702.137a/spectacle"), 0),
        )])
        .unwrap_err();
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotCast {
            spell: skewer.into()
        }),
        "702.137a: no opponent has lost life, so the announced spectacle form is refused"
    );
    assert!(game.card(skewer).is_in(HAND).of(p1));
    assert_eq!(game.mana_pool(p1), mana![2, R]);
    game.play([
        p1.cast(skewer).targeting(p2).pass_priority(),
        p2.pass_priority(),
    ])?;
    assert_eq!(game.life(p2), 17);
    assert_eq!(game.mana_pool(p1), mana![]);
    Ok(())
}

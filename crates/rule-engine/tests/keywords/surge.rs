use crate::BATTLEFIELD;
use crate::HAND;
use crate::actions;
use crate::mana;
use crate::stack;
use crate::testing::*;
use vocabulary::terms;

#[test]
fn casting_goblin_freerunner_for_its_surge_cost_after_casting_another_spell() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([LIGHTNING_BOLT, GOBLIN_FREERUNNER]).mana_pool(mana![R, R, R]),
        P2,
    ]);
    let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
    let [freerunner] = game.player(p1).cards_in(HAND).exactly::<1>(GOBLIN_FREERUNNER)?;
    game.play([
        p1.cast(bolt).targeting(p2).pass_priority(),
        p2.pass_priority(),
    ])?;
    assert_eq!(game.life(p2), 17);
    game.assert_legal_actions_agree()?;
    game.play([p1.cast_in_form(
        freerunner,
        terms::CastForm::Alternative(terms::KeywordId("702.117a/surge"), 0),
    )])?;
    assert!(
        game.pending_choice().is_none(),
        "601.2b: the announced surge form is not re-asked"
    );
    assert_eq!(
        game.mana_pool(p1),
        mana![],
        "bolt {{R}} plus the {{1}}{{R}} surge cost, not the {{3}}{{R}} mana cost, spent the pool"
    );
    let [on_stack] = game.stack().exactly::<1>(GOBLIN_FREERUNNER)?;
    let alternative = game
        .app
        .world()
        .get::<stack::CastWithAlternativeCost>(*on_stack)
        .cloned()
        .expect("surge cast should be marked with its alternative cost");
    assert_eq!(alternative.id, terms::KeywordId("702.117a/surge"));
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GOBLIN_FREERUNNER)?;
    assert_eq!(game.mana_pool(p1), mana![]);
    Ok(())
}

#[test]
fn casting_goblin_freerunner_for_its_mana_cost_when_no_other_spell_was_cast_this_turn() -> TestResult
{
    let (mut game, [p1, p2]) =
        MockGame::new([P1.hand([GOBLIN_FREERUNNER]).mana_pool(mana![3, R]), P2]);
    let [freerunner] = game.player(p1).cards_in(HAND).exactly::<1>(GOBLIN_FREERUNNER)?;
    game.assert_legal_actions_agree()?;
    let err = game
        .play([p1.cast_in_form(
            freerunner,
            terms::CastForm::Alternative(terms::KeywordId("702.117a/surge"), 0),
        )])
        .unwrap_err();
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotCast {
            spell: freerunner.into()
        }),
        "702.117a: no other spell was cast this turn, so the announced surge form is refused"
    );
    assert!(game.card(freerunner).is_in(HAND).of(p1));
    assert_eq!(game.mana_pool(p1), mana![3, R]);
    game.play([p1.cast(freerunner).pass_priority(), p2.pass_priority()])?;
    assert_eq!(game.last_rejection(), None);
    game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GOBLIN_FREERUNNER)?;
    assert_eq!(game.mana_pool(p1), mana![]);
    Ok(())
}

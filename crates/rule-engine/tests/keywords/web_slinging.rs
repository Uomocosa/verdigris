use crate::BATTLEFIELD;
use crate::HAND;
use crate::actions;
use crate::mana;
use crate::stack;
use crate::testing::*;
use magic_vocabulary::terms;

#[test]
fn casting_spider_man_web_slinger_with_web_slinging_returns_a_tapped_creature_to_its_owners_hand()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield_tapped([GRIZZLY_BEARS])
            .hand([SPIDER_MAN_WEB_SLINGER])
            .mana_pool(mana![2, W]),
        P2,
    ]);
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [spider] = game.player(p1).cards_in(HAND).exactly::<1>(SPIDER_MAN_WEB_SLINGER)?;
    game.play([p1.cast_in_form(
        spider,
        terms::CastForm::Alternative(terms::KeywordId("702.188a/web-slinging"), 0),
    )])?;
    game.play([p1.choose([bears])])?;
    assert_eq!(
        game.last_rejection(),
        None,
        "702.188a: paying the web-slinging cost: {:?}",
        game.last_rejection()
    );
    assert!(
        game.moved(bears).to(HAND).of(p1),
        "702.188a: the tapped creature returns to its owner's hand"
    );
    game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
    assert_eq!(
        game.mana_pool(p1),
        mana![2],
        "{{W}} for web-slinging, not {{2}}{{W}}"
    );
    let [on_stack] = game.stack().exactly::<1>(SPIDER_MAN_WEB_SLINGER)?;
    let alternative = game
        .app
        .world()
        .get::<stack::CastWithAlternativeCost>(*on_stack)
        .cloned()
        .expect("web-slinging cast should be marked with its alternative cost");
    assert_eq!(alternative.id, terms::KeywordId("702.188a/web-slinging"));
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.expect([P1.hand([GRIZZLY_BEARS]).battlefield([SPIDER_MAN_WEB_SLINGER])])?;
    Ok(())
}

#[test]
fn spider_man_web_slinger_with_no_tapped_creature_is_not_offered_web_slinging() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS]).hand([SPIDER_MAN_WEB_SLINGER]).mana_pool(mana![2, W]),
        P2,
    ]);
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [spider] = game.player(p1).cards_in(HAND).exactly::<1>(SPIDER_MAN_WEB_SLINGER)?;
    let err = game
        .play([p1.cast_in_form(
            spider,
            terms::CastForm::Alternative(terms::KeywordId("702.188a/web-slinging"), 0),
        )])
        .unwrap_err();
    let [spider_back] = game.player(p1).cards_in(HAND).exactly::<1>(SPIDER_MAN_WEB_SLINGER)?;
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotPay {
            spell: spider_back.into()
        }),
        "702.188a: no offering condition is written; the engine refuses the unpayable \
         alternative cost at 601.2h instead"
    );
    assert!(game.card(spider_back).is_in(HAND).of(p1));
    assert!(game.card(bears).is_in(BATTLEFIELD).of(p1));
    assert!(!game.is_tapped(bears));
    assert_eq!(game.mana_pool(p1), mana![2, W]);
    assert!(game.pending_choice().is_none());
    assert!(!game.stack().has(SPIDER_MAN_WEB_SLINGER));
    Ok(())
}

use crate::EXILE;
use crate::GRAVEYARD;
use crate::HAND;
use crate::actions;
use crate::cards;
use crate::mana;
use crate::stack;
use crate::testing::*;
use magic_vocabulary::terms;

#[test]
fn casting_a_flashback_spell_from_graveyard_pays_flashback_cost() -> TestResult {
    let (mut game, [p1, p2]) =
        MockGame::new([P1.graveyard([THINK_TWICE]).mana_pool(mana![2, U]), P2]);
    let [think_twice] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(THINK_TWICE)?;
    let err = game.play([p1.cast(think_twice)]).unwrap_err();
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotCast {
            spell: think_twice.into()
        }),
        "601.3e: a Normal cast from the graveyard is refused; only the announced flashback form may cast it"
    );
    assert!(game.card(think_twice).is_in(GRAVEYARD).of(p1));
    assert_eq!(game.mana_pool(p1), mana![2, U]);
    let err = game
        .play([p1.cast_in_form(
            think_twice,
            terms::CastForm::Alternative(terms::KeywordId("702.185a/warp"), 0),
        )])
        .unwrap_err();
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotCast {
            spell: think_twice.into()
        })
    );
    assert!(game.card(think_twice).is_in(GRAVEYARD).of(p1));
    assert_eq!(game.mana_pool(p1), mana![2, U]);
    game.play([p1.cast_in_form(
        think_twice,
        terms::CastForm::Alternative(terms::KeywordId("702.34a/flashback"), 0),
    )])?;
    assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
    let [on_stack] = game.stack().exactly::<1>(THINK_TWICE)?;
    let alternative = game
        .app
        .world()
        .get::<stack::CastWithAlternativeCost>(*on_stack)
        .cloned()
        .expect("flashback cast should be marked with its alternative cost");
    assert_eq!(alternative.id, terms::KeywordId("702.34a/flashback"));
    assert_eq!(alternative.from, Some(terms::ZoneName::Graveyard));
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    let [_drawn] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
    assert!(game.moved(think_twice).to(EXILE).of(p1));
    assert!(!game.card(think_twice).is_in(GRAVEYARD).of(p1));
    Ok(())
}
#[test]
fn casting_a_flashback_spell_from_graveyard_without_enough_mana_returns_it_to_graveyard()
-> TestResult {
    let (mut game, [p1, ..]) =
        MockGame::new([P1.graveyard([THINK_TWICE]).mana_pool(mana![1, U]), P2]);
    let [think_twice] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(THINK_TWICE)?;
    let err = game.play([p1.cast(think_twice)]).unwrap_err();
    let [think_twice_back] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(THINK_TWICE)?;
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotCast {
            spell: think_twice_back.into()
        }),
        "601.3e: a Normal cast from the graveyard is refused before the cost is ever reached"
    );
    assert!(game.card(think_twice).is_in(GRAVEYARD).of(p1));
    let err = game
        .play([p1.cast_in_form(
            think_twice_back,
            terms::CastForm::Alternative(terms::KeywordId("702.34a/flashback"), 0),
        )])
        .unwrap_err();
    let [think_twice_back] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(THINK_TWICE)?;
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotPay {
            spell: think_twice_back.into()
        }),
        "the announced flashback cost cannot be paid, so the cast is returned, not cast for its mana cost"
    );
    assert_eq!(game.mana_pool(p1), mana![1, U]);
    Ok(())
}
#[test]
fn casting_a_flashback_spell_from_graveyard_and_countering_it_exiles_it() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.graveyard([THINK_TWICE]).mana_pool(mana![2, U]),
        P2.hand([CANCEL]).mana_pool(mana![1, U, U]),
    ]);
    let [think_twice] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(THINK_TWICE)?;
    let [cancel] = game.player(p2).cards_in(HAND).exactly::<1>(CANCEL)?;

    game.play([p1
        .cast_in_form(
            think_twice,
            terms::CastForm::Alternative(terms::KeywordId("702.34a/flashback"), 0),
        )
        .pass_priority()])?;
    let [think_twice_on_stack] = game.stack().exactly::<1>(THINK_TWICE)?;
    game.play([
        p2.cast(cancel).targeting(think_twice_on_stack).pass_priority(),
        p1.pass_priority(),
    ])?;

    assert!(game.moved(think_twice).to(EXILE).of(p1));
    assert!(!game.card(think_twice).is_in(GRAVEYARD).of(p1));
    assert!(game.moved(cancel).to(GRAVEYARD).of(p2));
    Ok(())
}

use crate::HAND;
use crate::actions;
use crate::mana;
use crate::stack;
use crate::testing::*;
use crate::{BATTLEFIELD, GRAVEYARD};
use magic_vocabulary::terms;

#[test]
fn casting_electros_bolt_with_mayhem_after_discarding_it_this_turn_deals_four_damage() -> TestResult
{
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([FAITHLESS_SALVAGING, ELECTROS_BOLT, GRIZZLY_BEARS]).mana_pool(mana![4, R, R, R]),
        P2.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS]),
    ]);
    let [salvaging] = game.player(p1).cards_in(HAND).exactly::<1>(FAITHLESS_SALVAGING)?;
    let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(ELECTROS_BOLT)?;
    let [bears, second_bears] =
        game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
    game.play([p1.cast(salvaging).pass_priority(), p2.pass_priority()])?;
    for _ in 0..10 {
        if game.pending_choice().is_some() {
            break;
        }
        game.tick();
    }
    game.play([p1.discard([bolt])])?;
    game.tick();
    game.tick();
    assert!(game.moved(bolt).to(GRAVEYARD).of(p1));
    let [bolt_in_graveyard] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ELECTROS_BOLT)?;
    game.play([p1.cast_in_form(
        bolt_in_graveyard,
        terms::CastForm::Alternative(terms::KeywordId("702.187a/mayhem"), 0),
    )])?;
    game.tick();
    game.tick();
    assert_eq!(
        game.last_rejection(),
        None,
        "accepting mayhem: {:?}",
        game.last_rejection()
    );
    let [on_stack] = game.stack().exactly::<1>(ELECTROS_BOLT)?;
    let alternative = game
        .app
        .world()
        .get::<stack::CastWithAlternativeCost>(*on_stack)
        .cloned()
        .expect("mayhem cast should be marked with its alternative cost");
    assert_eq!(alternative.id, terms::KeywordId("702.187a/mayhem"));
    game.play([
        TestPlayerActions::of(p1).targeting(bears).pass_priority(),
        p2.pass_priority(),
    ])?;
    assert_eq!(
        game.mana_pool(p1),
        mana![2, R],
        "{{1}}{{R}} for salvaging and {{1}}{{R}} for mayhem"
    );
    assert!(game.moved(bears).to(GRAVEYARD).of(p2));
    assert!(game.moved(bolt).to(GRAVEYARD).of(p1));
    let [bolt_again] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ELECTROS_BOLT)?;
    let err = game.play([p1.cast(bolt_again).targeting(second_bears)]).unwrap_err();
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotCast {
            spell: bolt_again.into()
        }),
        "400.7: the card that came back to the graveyard after resolving is a new object, not the card discarded this turn"
    );
    assert!(game.card(bolt_again).is_in(GRAVEYARD).of(p1));
    assert_eq!(game.mana_pool(p1), mana![2, R]);
    assert!(game.card(second_bears).is_in(BATTLEFIELD).of(p2));
    assert!(!game.stack().has(ELECTROS_BOLT));
    Ok(())
}

#[test]
fn electros_bolt_in_the_graveyard_not_discarded_this_turn_cannot_be_cast() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.graveyard([ELECTROS_BOLT]).mana_pool(mana![2, R, R]),
        P2.battlefield([GRIZZLY_BEARS]),
    ]);
    let [bolt] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ELECTROS_BOLT)?;
    let err = game.play([p1.cast(bolt)]).unwrap_err();
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotCast { spell: bolt.into() })
    );
    assert!(game.card(bolt).is_in(GRAVEYARD).of(p1));
    assert_eq!(game.mana_pool(p1), mana![2, R, R]);
    assert!(!game.stack().has(ELECTROS_BOLT));
    let err = game
        .play([p1.cast_in_form(
            bolt,
            terms::CastForm::Alternative(terms::KeywordId("702.187a/mayhem"), 0),
        )])
        .unwrap_err();
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotCast { spell: bolt.into() }),
        "702.187b: mayhem only if discarded this turn"
    );
    assert!(game.card(bolt).is_in(GRAVEYARD).of(p1));
    assert_eq!(game.mana_pool(p1), mana![2, R, R]);
    assert!(!game.stack().has(ELECTROS_BOLT));
    Ok(())
}

#[test]
fn electros_bolt_cannot_be_cast_after_discarding_a_different_card_this_turn() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([FAITHLESS_SALVAGING, GRIZZLY_BEARS, FOREST])
            .graveyard([ELECTROS_BOLT])
            .mana_pool(mana![3, R, R]),
        P2.battlefield([GRIZZLY_BEARS]),
    ]);
    let [salvaging] = game.player(p1).cards_in(HAND).exactly::<1>(FAITHLESS_SALVAGING)?;
    let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(salvaging).pass_priority(), p2.pass_priority()])?;
    for _ in 0..10 {
        if game.pending_choice().is_some() {
            break;
        }
        game.tick();
    }
    game.play([p1.discard([bears])])?;
    assert!(game.moved(bears).to(GRAVEYARD).of(p1));
    let [bolt_in_graveyard] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ELECTROS_BOLT)?;
    let err = game.play([p1.cast(bolt_in_graveyard)]).unwrap_err();
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotCast {
            spell: bolt_in_graveyard.into()
        })
    );
    assert!(game.card(bolt_in_graveyard).is_in(GRAVEYARD).of(p1));
    assert_eq!(game.mana_pool(p1), mana![2, R]);
    assert!(!game.stack().has(ELECTROS_BOLT));
    Ok(())
}

#[test]
fn declining_mayhem_from_the_graveyard_aborts_the_cast_instead_of_paying_the_mana_cost()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([FAITHLESS_SALVAGING, ELECTROS_BOLT, FOREST]).mana_pool(mana![3, R, R]),
        P2.battlefield([GRIZZLY_BEARS]),
    ]);
    let [salvaging] = game.player(p1).cards_in(HAND).exactly::<1>(FAITHLESS_SALVAGING)?;
    let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(ELECTROS_BOLT)?;
    game.play([p1.cast(salvaging).pass_priority(), p2.pass_priority()])?;
    for _ in 0..10 {
        if game.pending_choice().is_some() {
            break;
        }
        game.tick();
    }
    game.play([p1.discard([bolt])])?;
    assert!(game.moved(bolt).to(GRAVEYARD).of(p1));
    let [bolt_in_graveyard] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ELECTROS_BOLT)?;
    let err = game.play([p1.cast(bolt_in_graveyard).decline()]).unwrap_err();
    let [bolt_back] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ELECTROS_BOLT)?;
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotCast {
            spell: bolt_back.into()
        })
    );
    assert!(game.moved(bolt).to(GRAVEYARD).of(p1));
    assert_eq!(
        game.mana_pool(p1),
        mana![2, R],
        "only salvaging's {{1}}{{R}} was paid; declining mayhem pays no mana cost"
    );
    assert!(!game.stack().has(ELECTROS_BOLT));
    Ok(())
}

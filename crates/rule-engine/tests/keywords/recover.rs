use crate::EXILE;
use crate::mana;
use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, GRAVEYARD, HAND};

#[test]
fn recover_may_pay_to_return_the_card_from_the_graveyard() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
        P1.graveyard([ICEFALL]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![R, R]),
        P2.active().hand([MURDER]).mana_pool(mana![1, B, B]),
    ]);
    let [icefall] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ICEFALL)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
    game.play([
        p2.cast(murder).targeting(bears).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(game.moved(bears).to(GRAVEYARD).of(p1));
    game.play([p2.pass_priority(), p1.pass_priority()])?;
    assert!(
        game.pending_choice().is_some(),
        "702.59a: the recover may is asked as the trigger resolves"
    );
    game.play([p1.accept()])?;
    game.tick();
    game.tick();
    game.tick();
    assert!(
        game.moved(icefall).to(HAND).of(p1),
        "702.59a: paid, return this card from your graveyard to your hand"
    );
    assert_eq!(game.mana_pool(p1), mana![]);
    Ok(())
}

#[test]
fn declining_recover_exiles_the_card() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
        P1.graveyard([ICEFALL]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![R, R]),
        P2.active().hand([MURDER]).mana_pool(mana![1, B, B]),
    ]);
    let [icefall] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ICEFALL)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
    game.play([
        p2.cast(murder).targeting(bears).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(game.moved(bears).to(GRAVEYARD).of(p1));
    game.play([p2.pass_priority(), p1.pass_priority()])?;
    game.play([p1.decline()])?;
    game.tick();
    game.tick();
    assert!(
        game.moved(icefall).to(EXILE).of(p1),
        "702.59a: otherwise, exile this card"
    );
    assert_eq!(game.mana_pool(p1), mana![R, R]);
    Ok(())
}

#[test]
fn recover_without_mana_is_exiled_without_a_question() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
        P1.graveyard([ICEFALL]).battlefield([GRIZZLY_BEARS]),
        P2.active().hand([MURDER]).mana_pool(mana![1, B, B]),
    ]);
    let [icefall] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ICEFALL)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
    game.play([
        p2.cast(murder).targeting(bears).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(game.moved(bears).to(GRAVEYARD).of(p1));
    game.play([p2.pass_priority(), p1.pass_priority()])?;
    game.tick();
    game.tick();
    game.tick();
    assert!(
        game.pending_choice().is_none(),
        "118.12: nothing can pay, so no question is asked"
    );
    assert!(
        game.moved(icefall).to(EXILE).of(p1),
        "702.59a/118.12: the cost can't be paid, so exile this card"
    );
    Ok(())
}

#[test]
fn an_opponents_creature_dying_does_not_trigger_your_recover() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.graveyard([ICEFALL]).hand([MURDER]).mana_pool(mana![1, B, B, R, R]),
        P2.battlefield([GRIZZLY_BEARS]),
    ]);
    let [_icefall] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ICEFALL)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
    game.play([
        p1.cast(murder).targeting(bears).pass_priority(),
        p2.pass_priority(),
    ])?;
    assert!(game.moved(bears).to(GRAVEYARD).of(p2));
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(
        game.pending_choice().is_none(),
        "702.59a: a creature put into an opponent's graveyard is not \"your graveyard\""
    );
    assert!(game.player(p1).cards_in(GRAVEYARD).has(ICEFALL));
    Ok(())
}

#[test]
fn recover_does_not_trigger_while_the_card_is_in_hand() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
        P1.hand([ICEFALL]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![R, R]),
        P2.active().hand([MURDER]).mana_pool(mana![1, B, B]),
    ]);
    let [_icefall] = game.player(p1).cards_in(HAND).exactly::<1>(ICEFALL)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
    game.play([
        p2.cast(murder).targeting(bears).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(game.moved(bears).to(GRAVEYARD).of(p1));
    game.play([p2.pass_priority(), p1.pass_priority()])?;
    assert!(
        game.pending_choice().is_none(),
        "702.59a/113.6b: recover functions only while the card is in a graveyard"
    );
    assert!(game.player(p1).cards_in(HAND).has(ICEFALL));
    Ok(())
}

#[test]
fn a_stolen_creature_dying_triggers_only_its_owners_recover() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([ACT_OF_TREASON, MURDER]).mana_pool(mana![3, R, B, B, R, R]).graveyard([ICEFALL]),
        P2.battlefield([GRIZZLY_BEARS]).graveyard([ICEFALL]).mana_pool(mana![R, R]),
    ]);
    let [treason] = game.player(p1).cards_in(HAND).exactly::<1>(ACT_OF_TREASON)?;
    let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [icefall_p1] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ICEFALL)?;
    let [icefall_p2] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(ICEFALL)?;
    game.play([
        p1.cast(treason).targeting(bears).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([
        p1.cast(murder).targeting(bears).pass_priority(),
        p2.pass_priority(),
    ])?;
    assert!(
        game.moved(bears).to(GRAVEYARD).of(p2),
        "400.3: a creature you control but don't own goes to its owner's graveyard"
    );
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(
        matches!(
            game.pending_choice(),
            Some(crate::actions::Choice::Pick(pick)) if pick.player == p2.id
        ),
        "702.59a: only the owner's recover is asked (\"your graveyard\", 400.3)"
    );
    game.play([p2.accept()])?;
    game.tick();
    game.tick();
    game.tick();
    assert!(
        game.moved(icefall_p2).to(HAND).of(p2),
        "702.59a: the owner pays {{R}}{{R}} and returns their Icefall"
    );
    assert!(
        game.card(icefall_p1).is_in(GRAVEYARD).of(p1),
        "702.59a: the thief's recover never triggered"
    );
    assert_eq!(
        game.mana_pool(p2),
        mana![],
        "the owner paid the recover cost"
    );
    assert_eq!(
        game.mana_pool(p1),
        mana![R, R],
        "only Act of Treason and Murder were paid"
    );
    assert!(game.pending_choice().is_none());
    Ok(())
}

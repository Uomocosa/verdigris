use crate::BATTLEFIELD;
use crate::EXILE;
use crate::GRAVEYARD;
use crate::HAND;
use crate::actions;
use crate::mana;
use crate::testing::*;

#[test]
fn consign_from_hand_then_oblivion_from_the_graveyard_exiles_the_card() -> TestResult {
    let consign =
        magic_vocabulary::terms::CastForm::SplitHalf(magic_vocabulary::terms::Face::Front);
    let oblivion =
        magic_vocabulary::terms::CastForm::SplitHalf(magic_vocabulary::terms::Face::Back);
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([CONSIGN_OBLIVION]).mana_pool(mana![1, U, 4, B]),
        P2.battlefield([GRIZZLY_BEARS]).hand([GRIZZLY_BEARS, GRIZZLY_BEARS]),
    ]);
    let [card] = game.player(p1).cards_in(HAND).exactly::<1>(CONSIGN_OBLIVION)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [discard_1, discard_2] = game.player(p2).cards_in(HAND).exactly::<2>(GRIZZLY_BEARS)?;
    game.play([
        p1.cast_in_form(card, consign).targeting(bears).pass_priority(),
        p2.pass_priority(),
    ])?;
    assert!(
        game.moved(bears).to(HAND).of(p2),
        "Consign bounced the Bears"
    );
    assert!(
        game.moved(card).to(GRAVEYARD).of(p1),
        "702.127a: the left half was cast from hand, so it goes to the graveyard"
    );
    let [card] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(CONSIGN_OBLIVION)?;
    game.play([
        p1.cast_in_form(card, oblivion).targeting(p2).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([p2.discard([discard_1, discard_2])])?;
    game.tick();
    game.tick();
    assert!(
        game.moved(discard_1).to(GRAVEYARD).of(p2),
        "Oblivion resolved"
    );
    assert!(
        game.moved(discard_2).to(GRAVEYARD).of(p2),
        "Oblivion resolved"
    );
    assert!(
        game.moved(card).to(EXILE).of(p1),
        "702.127a: cast from a graveyard, exiled instead of the graveyard"
    );
    assert!(!game.player(p1).cards_in(GRAVEYARD).has(CONSIGN_OBLIVION));
    game.assert_legal_actions_agree()?;
    Ok(())
}
#[test]
fn oblivion_cannot_be_cast_from_hand() -> TestResult {
    let oblivion =
        magic_vocabulary::terms::CastForm::SplitHalf(magic_vocabulary::terms::Face::Back);
    let (mut game, [p1, _p2]) =
        MockGame::new([P1.hand([CONSIGN_OBLIVION]).mana_pool(mana![4, B]), P2]);
    let [card] = game.player(p1).cards_in(HAND).exactly::<1>(CONSIGN_OBLIVION)?;
    game.act(
        p1,
        actions::Action::from_cast_in_form(card.into(), oblivion),
    )?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotCast { spell: card.into() }),
        "702.127a: this half can’t be cast from any zone other than a graveyard"
    );
    assert!(game.card(card).is_in(HAND).of(p1));
    assert_eq!(game.mana_pool(p1), mana![4, B]);
    game.assert_legal_actions_agree()?;
    Ok(())
}
#[test]
fn consign_cannot_be_cast_from_the_graveyard() -> TestResult {
    let consign =
        magic_vocabulary::terms::CastForm::SplitHalf(magic_vocabulary::terms::Face::Front);
    let (mut game, [p1, _p2]) =
        MockGame::new([P1.graveyard([CONSIGN_OBLIVION]).mana_pool(mana![1, U]), P2]);
    let [card] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(CONSIGN_OBLIVION)?;
    game.act(p1, actions::Action::from_cast_in_form(card.into(), consign))?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotCast { spell: card.into() }),
        "702.127a: only the aftermath half may be cast from the graveyard"
    );
    assert!(game.card(card).is_in(GRAVEYARD).of(p1));
    assert_eq!(game.mana_pool(p1), mana![1, U]);
    game.assert_legal_actions_agree()?;
    Ok(())
}
#[test]
fn a_countered_oblivion_is_exiled_instead_of_the_graveyard() -> TestResult {
    let oblivion =
        magic_vocabulary::terms::CastForm::SplitHalf(magic_vocabulary::terms::Face::Back);
    let (mut game, [p1, p2]) = MockGame::new([
        P1.graveyard([CONSIGN_OBLIVION]).mana_pool(mana![4, B]),
        P2.hand([CANCEL]).mana_pool(mana![1, U, U]),
    ]);
    let [card] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(CONSIGN_OBLIVION)?;
    let [cancel] = game.player(p2).cards_in(HAND).exactly::<1>(CANCEL)?;
    game.play([p1.cast_in_form(card, oblivion).targeting(p2).pass_priority()])?;
    let [on_stack] = game.stack().exactly::<1>(CONSIGN_OBLIVION)?;
    game.play([
        p2.cast(cancel).targeting(on_stack).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(
        game.moved(card).to(EXILE).of(p1),
        "702.127a: exiled any time it would leave the stack, countered included"
    );
    assert!(!game.player(p1).cards_in(GRAVEYARD).has(CONSIGN_OBLIVION));
    game.assert_legal_actions_agree()?;
    Ok(())
}

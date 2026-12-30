use crate::EXILE;
use crate::actions;
use crate::cards;
use crate::mana;
use crate::testing::*;
use crate::{BATTLEFIELD, GRAVEYARD, HAND};
use magic_vocabulary::terms;

#[test]
fn beloved_beggar_cast_with_disturb_enters_with_its_back_face_up() -> TestResult {
    let disturb = terms::CastForm::BackFace(terms::KeywordId("702.146a/disturb"));
    let (mut game, [p1, p2]) =
        MockGame::new([P1.graveyard([BELOVED_BEGGAR]).mana_pool(mana![4, W, W]), P2]);
    let [beggar] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(BELOVED_BEGGAR)?;
    game.assert_legal_actions_agree()?;

    game.play([p1.cast_in_form(beggar, disturb)])?;
    assert_eq!(
        game.mana_pool(p1),
        mana![],
        "702.146a: the disturb cost was paid, not the printed mana cost"
    );
    let [on_stack] = game.stack().exactly::<1>(BELOVED_BEGGAR)?;
    game.read_rules(|answers, _legal| {
        let spell = answers.rules.characteristics(*on_stack, false);
        assert_eq!(
            &*spell.name, "Generous Soul",
            "712.8c: the spell has only the characteristics of its back face"
        );
        assert_eq!(spell.power_toughness, Some(crate::pt!(4, 4)));
        assert_eq!(
            spell.mana_value, 2,
            "712.8c: its mana value is calculated using the mana cost of its front face"
        );
        assert!(
            spell.keywords.iter().any(|keyword| keyword.id.0 == "702.9/flying"),
            "712.8c: the back face's flying"
        );
    })
    .unwrap();
    let definition = game.get::<cards::CardDefinition>(*on_stack).unwrap();
    assert_eq!(
        definition.up(),
        terms::Face::Back,
        "712.11a: put on the stack with its back face up"
    );

    game.play([p1.pass_priority(), p2.pass_priority()])?;
    let [soul] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BELOVED_BEGGAR)?;
    let definition = game.get::<cards::CardDefinition>(*soul).unwrap();
    assert_eq!(
        definition.up(),
        terms::Face::Back,
        "702.146b: enters the battlefield with its back face up"
    );
    assert_eq!(&*definition.name, "Generous Soul");
    assert_eq!(game.pt(soul), Some(crate::pt!(4, 4)));
    game.assert_legal_actions_agree()?;
    Ok(())
}

#[test]
fn beloved_beggar_cannot_be_cast_with_disturb_from_hand() -> TestResult {
    let disturb = terms::CastForm::BackFace(terms::KeywordId("702.146a/disturb"));
    let (mut game, [p1, _p2]) =
        MockGame::new([P1.hand([BELOVED_BEGGAR]).mana_pool(mana![4, W, W]), P2]);
    let [beggar] = game.player(p1).cards_in(HAND).exactly::<1>(BELOVED_BEGGAR)?;
    game.assert_legal_actions_agree()?;

    let err = game.play([p1.cast_in_form(beggar, disturb)]).unwrap_err();
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotCast {
            spell: beggar.into()
        }),
        "702.146a: disturb cast is from your graveyard, not from hand"
    );
    assert!(game.card(beggar).is_in(HAND).of(p1));
    assert_eq!(game.mana_pool(p1), mana![4, W, W]);
    Ok(())
}

#[test]
fn beloved_beggar_cast_normally_is_its_front_face_and_dies_to_the_graveyard() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([BELOVED_BEGGAR]).mana_pool(mana![1, W]),
        P2.hand([MURDER]).mana_pool(mana![1, B, B]),
    ]);
    let [beggar] = game.player(p1).cards_in(HAND).exactly::<1>(BELOVED_BEGGAR)?;
    let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;

    game.play([p1.cast(beggar)])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    let [beggar] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BELOVED_BEGGAR)?;
    let definition = game.get::<cards::CardDefinition>(*beggar).unwrap();
    assert_eq!(
        definition.up(),
        terms::Face::Front,
        "712.11: a double-faced spell is cast with its front face up by default"
    );
    assert_eq!(&*definition.name, "Beloved Beggar");
    assert_eq!(game.pt(beggar), Some(crate::pt!(0, 4)));

    game.play([
        p1.pass_priority(),
        p2.cast(murder).targeting(beggar).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(
        game.moved(beggar).to(GRAVEYARD).of(p1),
        "the front face has no exile-instead ability"
    );
    Ok(())
}

#[test]
fn generous_soul_is_exiled_instead_of_the_graveyard_when_it_would_die() -> TestResult {
    let disturb = terms::CastForm::BackFace(terms::KeywordId("702.146a/disturb"));
    let (mut game, [p1, p2]) = MockGame::new([
        P1.graveyard([BELOVED_BEGGAR]).mana_pool(mana![4, W, W]),
        P2.hand([MURDER]).mana_pool(mana![1, B, B]),
    ]);
    let [beggar] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(BELOVED_BEGGAR)?;
    let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;

    game.play([
        p1.cast_in_form(beggar, disturb).pass_priority(),
        p2.pass_priority(),
    ])?;
    let [soul] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BELOVED_BEGGAR)?;
    game.play([
        p1.pass_priority(),
        p2.cast(murder).targeting(soul).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(
        game.moved(soul).to(EXILE).of(p1),
        "if Generous Soul would be put into a graveyard from anywhere, exile it instead"
    );
    assert!(!game.card(soul).is_in(GRAVEYARD).of(p1));
    Ok(())
}

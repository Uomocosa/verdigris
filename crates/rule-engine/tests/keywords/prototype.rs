use crate::GRAVEYARD;
use crate::cards;
use crate::mana;
use crate::testing::*;
use crate::{BATTLEFIELD, HAND};
use magic_vocabulary::terms;

#[test]
fn rust_goliath_cast_prototyped_uses_the_alternative_characteristics() -> TestResult {
    let prototype = terms::CastForm::Prototype(terms::KeywordId("702.160a/prototype"));
    let (mut game, [p1, p2]) =
        MockGame::new([P1.hand([RUST_GOLIATH]).mana_pool(mana![3, G, G]), P2]);
    let [goliath] = game.player(p1).cards_in(HAND).exactly::<1>(RUST_GOLIATH)?;
    game.assert_legal_actions_agree()?;

    game.play([p1.cast_in_form(goliath, prototype)])?;
    assert_eq!(
        game.mana_pool(p1),
        mana![],
        "702.160a: the prototype cost was paid, not the printed mana cost"
    );
    let [on_stack] = game.stack().exactly::<1>(RUST_GOLIATH)?;
    game.read_rules(|answers, _legal| {
        assert_eq!(answers.rules.announced_form(*on_stack), prototype);
        let spell = answers.rules.characteristics(*on_stack, false);
        assert_eq!(spell.power_toughness, Some(crate::pt!(3, 5)), "718.3b");
        assert_eq!(
            spell.mana_value, 5,
            "718.3a: only the alternative mana cost"
        );
        assert_eq!(spell.colors, vec![cards::Color::Green], "718.3b");
        assert_eq!(
            spell.types,
            vec![cards::CardType::Artifact, cards::CardType::Creature],
            "718.5: types remain the same"
        );
        assert!(
            spell.keywords.iter().any(|keyword| keyword.id.0 == "702.17/reach"),
            "718.5: reach remains"
        );
    })
    .unwrap();
    assert!(
        game.has::<cards::Prototyped>(*on_stack),
        "718.3b: a prototyped spell"
    );

    game.play([p1.pass_priority(), p2.pass_priority()])?;
    let [goliath] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RUST_GOLIATH)?;
    assert_eq!(game.pt(goliath), Some(crate::pt!(3, 5)), "718.3b");
    assert!(
        game.has::<cards::Prototyped>(goliath),
        "718.3b: the permanent it becomes is prototyped"
    );
    game.read_rules(|answers, _legal| {
        let permanent = answers.rules.characteristics(*goliath, false);
        assert_eq!(permanent.power_toughness, Some(crate::pt!(3, 5)));
        assert_eq!(permanent.mana_value, 5);
        assert_eq!(permanent.colors, vec![cards::Color::Green]);
    })
    .unwrap();
    game.assert_legal_actions_agree()?;
    Ok(())
}

#[test]
fn rust_goliath_cast_normally_uses_its_printed_characteristics() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([P1.hand([RUST_GOLIATH]).mana_pool(mana![10]), P2]);
    let [goliath] = game.player(p1).cards_in(HAND).exactly::<1>(RUST_GOLIATH)?;

    game.play([p1.cast(goliath).decline()])?;
    let [on_stack] = game.stack().exactly::<1>(RUST_GOLIATH)?;
    game.read_rules(|answers, _legal| {
        let spell = answers.rules.characteristics(*on_stack, false);
        assert_eq!(spell.power_toughness, Some(crate::pt!(10, 10)));
        assert_eq!(spell.mana_value, 10);
        assert!(spell.colors.is_empty(), "718.4: normal characteristics");
    })
    .unwrap();
    assert!(
        !game.has::<cards::Prototyped>(*on_stack),
        "702.160a: cast normally is not prototyped"
    );

    game.play([p1.pass_priority(), p2.pass_priority()])?;
    let [goliath] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RUST_GOLIATH)?;
    assert_eq!(game.pt(goliath), Some(crate::pt!(10, 10)));
    Ok(())
}

#[test]
fn a_prototyped_rust_goliath_dies_and_is_normal_in_the_graveyard() -> TestResult {
    let prototype = terms::CastForm::Prototype(terms::KeywordId("702.160a/prototype"));
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([RUST_GOLIATH]).mana_pool(mana![3, G, G]),
        P2.hand([MURDER]).mana_pool(mana![1, B, B]),
    ]);
    let [goliath] = game.player(p1).cards_in(HAND).exactly::<1>(RUST_GOLIATH)?;
    let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;

    game.play([
        p1.cast_in_form(goliath, prototype).pass_priority(),
        p2.pass_priority(),
    ])?;
    let [goliath] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RUST_GOLIATH)?;
    assert_eq!(game.pt(goliath), Some(crate::pt!(3, 5)));

    game.play([
        p1.pass_priority(),
        p2.cast(murder).targeting(goliath).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(game.moved(goliath).to(GRAVEYARD).of(p1));
    let [buried] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(RUST_GOLIATH)?;
    assert!(
        !game.has::<cards::Prototyped>(buried),
        "718.4: in every zone except the stack or the battlefield, only its normal characteristics"
    );
    let definition = game.get::<cards::CardDefinition>(*buried).unwrap();
    assert_eq!(definition.cost, crate::cost![10]);
    assert_eq!(definition.power_toughness, Some(crate::pt!(10, 10)));
    game.read_rules(|answers, _legal| {
        let buried_card = answers.rules.characteristics(*buried, false);
        assert_eq!(buried_card.power_toughness, Some(crate::pt!(10, 10)));
        assert_eq!(buried_card.mana_value, 10);
        assert!(
            buried_card.colors.is_empty(),
            "718.4: normal characteristics"
        );
    })
    .unwrap();
    Ok(())
}

#[test]
fn a_copy_of_a_prototyped_permanent_has_the_alternative_characteristics() -> TestResult {
    let prototype = magic_vocabulary::terms::CastForm::Prototype(
        magic_vocabulary::terms::KeywordId("702.160a/prototype"),
    );
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([RUST_GOLIATH, REPLICATION_TECHNIQUE]).mana_pool(mana![3, G, G, 4, U]),
        P2.battlefield([FOREST]),
    ]);
    let [goliath] = game.player(p1).cards_in(HAND).exactly::<1>(RUST_GOLIATH)?;
    let [technique] = game.player(p1).cards_in(HAND).exactly::<1>(REPLICATION_TECHNIQUE)?;
    let [their_forest] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;

    game.play([
        p1.cast_in_form(goliath, prototype).pass_priority(),
        p2.pass_priority(),
    ])?;
    let [goliath] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RUST_GOLIATH)?;
    assert_eq!(game.pt(goliath), Some(crate::pt!(3, 5)));

    game.play([
        p1.cast(technique).targeting(goliath).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([p1.accept()])?;
    game.play([
        p1.accept(),
        TestPlayerActions::of(p1).targeting(goliath),
        p2.accept(),
        TestPlayerActions::of(p2).targeting(their_forest),
    ])?;
    for _ in 0..8 {
        game.pass_priority_all()?;
    }
    let copies = game.player(p1).cards_in(BATTLEFIELD).exactly::<3>(RUST_GOLIATH)?;
    for copy in copies {
        assert_eq!(
            game.pt(copy),
            Some(crate::pt!(3, 5)),
            "718.3d: a copy of a permanent that was a prototyped spell has only the alternative power and toughness"
        );
    }
    Ok(())
}

use crate::cards;
use crate::mana;
use crate::testing::*;
use crate::{BATTLEFIELD, GRAVEYARD, HAND};
use vocabulary::terms;

#[test]
fn nyxborn_wolf_cast_bestowed_enters_attached_as_an_aura() -> TestResult {
    let bestow = terms::CastForm::Bestowed(terms::KeywordId("702.103a/bestow"));
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([NYXBORN_WOLF]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![4, G]),
        P2,
    ]);
    let [wolf] = game.player(p1).cards_in(HAND).exactly::<1>(NYXBORN_WOLF)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.assert_legal_actions_agree()?;

    game.play([p1.cast_in_form(wolf, bestow).targeting(bears)])?;
    assert_eq!(
        game.mana_pool(p1),
        mana![],
        "702.103a: the bestow cost was paid, not the printed mana cost"
    );
    let [wolf_on_stack] = game.stack().exactly::<1>(NYXBORN_WOLF)?;
    game.read_rules(|answers, _legal| {
        let spell = answers.rules.characteristics(*wolf_on_stack, false);
        assert_eq!(
            spell.types,
            vec![cards::CardType::Enchantment],
            "702.103b: as it is put on the stack it is an Aura enchantment"
        );
        assert_eq!(spell.power_toughness, None, "702.103b: not a creature");
    })
    .unwrap();

    game.play([p1.pass_priority(), p2.pass_priority()])?;
    let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(NYXBORN_WOLF)?;
    assert!(
        game.has::<cards::Bestowed>(wolf),
        "702.103b: the permanent it becomes is a bestowed Aura"
    );
    assert_eq!(
        game.get::<cards::Enchanting>(wolf).map(|enchanting| enchanting.0),
        Some(*bears),
        "702.103b: it enters attached to the creature it targeted"
    );
    assert!(
        !game.has::<cards::Creature>(wolf),
        "702.103b: a bestowed Aura is not a creature"
    );
    assert_eq!(game.pt(wolf), None, "208.3: a noncreature has no P/T");
    assert_eq!(
        game.pt(bears),
        Some(crate::pt!(5, 3)),
        "Enchanted creature gets +3/+1"
    );
    Ok(())
}

#[test]
fn bestowed_spell_with_an_illegal_target_resolves_as_a_creature() -> TestResult {
    let bestow = terms::CastForm::Bestowed(terms::KeywordId("702.103a/bestow"));
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([NYXBORN_WOLF]).mana_pool(mana![4, G]),
        P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]).battlefield([GRIZZLY_BEARS]),
    ]);
    let [wolf] = game.player(p1).cards_in(HAND).exactly::<1>(NYXBORN_WOLF)?;
    let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

    game.play([
        p1.cast_in_form(wolf, bestow).targeting(bears).pass_priority(),
        p2.cast(bolt).targeting(bears).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(game.moved(bears).to(GRAVEYARD).of(p2));

    let [bears_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(GRIZZLY_BEARS)?;
    let [bolt_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(LIGHTNING_BOLT)?;
    game.play([p2.arrange_graveyard([bears_buried, bolt_buried])])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;

    let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(NYXBORN_WOLF)?;
    assert!(
        !game.has::<cards::Bestowed>(wolf),
        "702.103e: it ceased to be bestowed as it began resolving"
    );
    assert!(
        game.has::<cards::Creature>(wolf),
        "702.103e: it resolves as a creature spell"
    );
    assert_eq!(game.pt(wolf), Some(crate::pt!(3, 1)));
    Ok(())
}

#[test]
fn nyxborn_wolf_cast_normally_is_a_creature() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([P1.hand([NYXBORN_WOLF]).mana_pool(mana![2, G]), P2]);
    let [wolf] = game.player(p1).cards_in(HAND).exactly::<1>(NYXBORN_WOLF)?;

    game.play([p1.cast(wolf)])?;
    game.play([p1.decline()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(NYXBORN_WOLF)?;
    assert!(
        !game.has::<cards::Bestowed>(wolf),
        "702.103a: a normal cast is not bestowed"
    );
    assert!(game.has::<cards::Creature>(wolf), "its printed type line");
    assert_eq!(game.pt(wolf), Some(crate::pt!(3, 1)));
    Ok(())
}

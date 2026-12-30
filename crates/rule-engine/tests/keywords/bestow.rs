use crate::cards;
use crate::mana;
use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, GRAVEYARD, HAND};
use magic_vocabulary::terms;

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

#[test]
fn a_bestowed_aura_that_phases_in_unattached_ceases_to_be_bestowed() -> TestResult {
    let bestow = terms::CastForm::Bestowed(terms::KeywordId("702.103a/bestow"));
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([NYXBORN_WOLF, TEFERIS_PROTECTION]).mana_pool(mana![4, G, 2, W]),
        P2.hand([MURDER]).mana_pool(mana![1, B, B]).battlefield([GRIZZLY_BEARS]),
    ]);
    let [wolf] = game.player(p1).cards_in(HAND).exactly::<1>(NYXBORN_WOLF)?;
    let [teferi] = game.player(p1).cards_in(HAND).exactly::<1>(TEFERIS_PROTECTION)?;
    let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

    game.play([
        p1.cast_in_form(wolf, bestow).targeting(bears).pass_priority(),
        p2.pass_priority(),
    ])?;
    let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(NYXBORN_WOLF)?;
    assert_eq!(
        game.get::<cards::Enchanting>(wolf),
        Some(cards::Enchanting(*bears)),
        "setup: the bestowed wolf is attached to the bears"
    );

    game.play([p1.cast(teferi).pass_priority(), p2.pass_priority()])?;
    assert!(
        game.has::<cards::PhasedOut>(wolf),
        "702.26b: the wolf phased out directly with its controller's other permanents"
    );
    assert!(
        !game.has::<cards::PhasedOutIndirectly>(wolf),
        "702.26b: directly, not indirectly"
    );

    game.play([
        p1.pass_priority(),
        p2.cast(murder).targeting(bears).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(game.moved(bears).to(GRAVEYARD).of(p2), "host is gone");
    let [bears_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(GRIZZLY_BEARS)?;
    let [murder_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(MURDER)?;
    game.play([p2.arrange_graveyard([bears_buried, murder_buried])])?;

    game.play([p1.end_turn(), p2.end_turn()])?;
    game.play([p2.pass_to(turns::Step::Upkeep)])?;
    assert!(
        game.has::<cards::PhasedOut>(wolf),
        "still out at the opponent's upkeep"
    );
    game.play([p1.end_turn(), p2.end_turn()])?;
    game.play([p1.pass_to(turns::Step::Upkeep)])?;
    game.tick();
    assert!(
        !game.has::<cards::PhasedOut>(wolf),
        "502.1: phased in at its controller's untap step"
    );
    let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(NYXBORN_WOLF)?;
    assert_eq!(
        game.get::<cards::Enchanting>(wolf),
        None,
        "702.26i: phases in unattached"
    );
    assert!(
        !game.has::<cards::Bestowed>(wolf),
        "702.103g: it ceased to be bestowed when it phased in unattached"
    );
    assert!(
        game.has::<cards::Creature>(wolf),
        "702.103g: it stays as a creature"
    );
    assert_eq!(game.pt(wolf), Some(crate::pt!(3, 1)));
    Ok(())
}

#[test]
fn bestowed_aura_whose_creature_dies_stays_as_a_creature() -> TestResult {
    let bestow = terms::CastForm::Bestowed(terms::KeywordId("702.103a/bestow"));
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([NYXBORN_WOLF]).mana_pool(mana![4, G]),
        P2.hand([MURDER]).mana_pool(mana![1, B, B]).battlefield([GRIZZLY_BEARS]),
    ]);
    let [wolf] = game.player(p1).cards_in(HAND).exactly::<1>(NYXBORN_WOLF)?;
    let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

    game.play([
        p1.cast_in_form(wolf, bestow).targeting(bears).pass_priority(),
        p2.pass_priority(),
    ])?;
    let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(NYXBORN_WOLF)?;
    assert_eq!(
        game.get::<cards::Enchanting>(wolf).map(|enchanting| enchanting.0),
        Some(*bears),
        "setup: the bestowed wolf is attached to the bears"
    );

    game.play([
        p1.pass_priority(),
        p2.cast(murder).targeting(bears).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(game.moved(bears).to(GRAVEYARD).of(p2));

    let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(NYXBORN_WOLF)?;
    assert!(
        !game.has::<cards::Bestowed>(wolf),
        "702.103f: it ceased to be bestowed when it became unattached"
    );
    assert!(
        game.has::<cards::Creature>(wolf),
        "702.103f: it stays as a creature"
    );
    assert_eq!(game.pt(wolf), Some(crate::pt!(3, 1)));
    Ok(())
}

#[test]
fn bestowed_aura_on_a_permanent_that_stops_being_a_creature_stays_as_a_creature() -> TestResult {
    let bestow = terms::CastForm::Bestowed(terms::KeywordId("702.103a/bestow"));
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([RABBIT_BATTERY, GRIZZLY_BEARS])
            .hand([NYXBORN_WOLF])
            .mana_pool(mana![4, G, R]),
        P2,
    ]);
    let [rabbit_battery] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RABBIT_BATTERY)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [wolf] = game.player(p1).cards_in(HAND).exactly::<1>(NYXBORN_WOLF)?;

    game.play([
        p1.cast_in_form(wolf, bestow).targeting(rabbit_battery).pass_priority(),
        p2.pass_priority(),
    ])?;
    let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(NYXBORN_WOLF)?;
    assert_eq!(
        game.get::<cards::Enchanting>(wolf),
        Some(cards::Enchanting(*rabbit_battery)),
        "setup: the bestowed wolf is attached to the rabbit battery"
    );

    game.play([
        p1.activate_ability(rabbit_battery.activated_ability_at(terms::AbilityIndex(0)))
            .targeting(bears),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;

    assert!(!game.has::<cards::Creature>(rabbit_battery));
    assert_eq!(
        game.get::<cards::Enchanting>(rabbit_battery),
        Some(cards::Enchanting(*bears)),
        "702.151b: the rabbit battery reconfigured onto the bears"
    );
    let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(NYXBORN_WOLF)?;
    assert!(
        !game.has::<cards::Bestowed>(wolf),
        "702.103f: attached to an illegal object, it became unattached and ceased to be bestowed"
    );
    assert_eq!(
        game.get::<cards::Enchanting>(wolf),
        None,
        "702.103f: it became unattached"
    );
    assert!(
        game.has::<cards::Creature>(wolf),
        "702.103f: it stays as a creature"
    );
    assert_eq!(game.pt(wolf), Some(crate::pt!(3, 1)));
    Ok(())
}

use crate::EXILE;
use crate::cards;
use crate::mana;
use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, GRAVEYARD, HAND};

#[test]
fn blind_hunter_drains_when_it_enters_and_when_the_creature_it_haunts_dies() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([BLIND_HUNTER]).mana_pool(mana![2, W, B]).battlefield([GRIZZLY_BEARS, WATCHWOLF]),
        P2.hand([MURDER, MURDER, MURDER]).mana_pool(mana![1, B, B, 1, B, B, 1, B, B]),
    ]);
    let [hunter_card] = game.player(p1).cards_in(HAND).exactly::<1>(BLIND_HUNTER)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;
    let [murder_hunter, murder_wolf, murder_bears] =
        game.player(p2).cards_in(HAND).exactly::<3>(MURDER)?;
    game.play([p1.cast(hunter_card).pass_priority(), p2.pass_priority()])?;
    game.play([TestPlayerActions::of(p1).targeting(p2)])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert_eq!(game.life(p2), 18, "702.55a: the enters drain");
    assert_eq!(game.life(p1), 22, "702.55a: the enters drain gains 2");
    let [hunter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BLIND_HUNTER)?;
    game.play([
        p1.pass_priority(),
        p2.cast(murder_hunter).targeting(hunter).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(game.moved(hunter).to(GRAVEYARD).of(p1));
    game.play([TestPlayerActions::of(p1).targeting(bears)])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(
        game.player(p1).cards_in(EXILE).has(BLIND_HUNTER),
        "702.55a: haunt exiles the dying permanent"
    );
    assert!(game.player(p1).cards_in(GRAVEYARD).has_no(BLIND_HUNTER));
    assert_eq!(game.life(p2), 18, "702.55a: dying does not drain");
    assert_eq!(game.life(p1), 22, "702.55a: dying does not drain");
    game.play([
        p1.pass_priority(),
        p2.cast(murder_wolf).targeting(wolf).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(game.moved(wolf).to(GRAVEYARD).of(p1));
    assert_eq!(
        game.trigger_sources().len(),
        0,
        "702.55b: a creature it does not haunt dying"
    );
    assert_eq!(
        game.life(p2),
        18,
        "702.55b: a creature it does not haunt dying"
    );
    assert_eq!(
        game.life(p1),
        22,
        "702.55b: a creature it does not haunt dying"
    );
    if game.priority_player() == Some(p1.id) {
        game.pass_priority()?;
    }
    game.play([
        p2.cast(murder_bears).targeting(bears).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(game.moved(bears).to(GRAVEYARD).of(p1));
    game.play([TestPlayerActions::of(p1).targeting(p1)])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert_eq!(
        game.life(p2),
        18,
        "702.55c: target player may be its controller; P2 is not chosen"
    );
    assert_eq!(game.life(p1), 22, "702.55c: chosen P1 loses 2 and gains 2");
    assert!(game.player(p1).cards_in(EXILE).has(BLIND_HUNTER));
    Ok(())
}

#[test]
fn blind_hunter_stays_in_the_graveyard_when_its_haunt_target_is_gone_on_resolution() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
        P1.battlefield([BLIND_HUNTER, GRIZZLY_BEARS]),
        P2.active().hand([MURDER, MURDER]).mana_pool(mana![1, B, B, 1, B, B]),
    ]);
    let [hunter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BLIND_HUNTER)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [murder_hunter, murder_bears] = game.player(p2).cards_in(HAND).exactly::<2>(MURDER)?;
    game.play([
        p2.cast(murder_hunter).targeting(hunter).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(game.moved(hunter).to(GRAVEYARD).of(p1));
    game.play([TestPlayerActions::of(p1).targeting(bears)])?;
    game.play([
        p2.cast(murder_bears).targeting(bears).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(game.moved(bears).to(GRAVEYARD).of(p1));
    game.play([p2.pass_priority(), p1.pass_priority()])?;
    assert!(
        game.player(p1).cards_in(GRAVEYARD).has(BLIND_HUNTER),
        "608.2b: an illegal haunt target leaves the card in the graveyard"
    );
    assert!(game.player(p1).cards_in(EXILE).has_no(BLIND_HUNTER));
    assert_eq!(game.life(p2), 20);
    assert_eq!(game.life(p1), 20);
    Ok(())
}

#[test]
fn the_haunted_creature_leaving_without_dying_does_not_trigger_haunt() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
        P1.battlefield([BLIND_HUNTER, GRIZZLY_BEARS]),
        P2.active().hand([MURDER, UNSUMMON]).mana_pool(mana![1, B, B, U]),
    ]);
    let [hunter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BLIND_HUNTER)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
    let [unsummon] = game.player(p2).cards_in(HAND).exactly::<1>(UNSUMMON)?;
    game.play([
        p2.cast(murder).targeting(hunter).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(game.moved(hunter).to(GRAVEYARD).of(p1));
    game.play([TestPlayerActions::of(p1).targeting(bears)])?;
    game.play([p2.pass_priority(), p1.pass_priority()])?;
    assert!(game.player(p1).cards_in(EXILE).has(BLIND_HUNTER));
    game.play([
        p2.cast(unsummon).targeting(bears).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(game.moved(bears).to(HAND).of(p1));
    assert_eq!(
        game.trigger_sources().len(),
        0,
        "702.55b: leaving without dying is not the haunted creature dying"
    );
    assert_eq!(game.life(p2), 20);
    assert_eq!(game.life(p1), 20);
    assert!(game.player(p1).cards_in(EXILE).has(BLIND_HUNTER));
    Ok(())
}

#[test]
fn a_stolen_blind_hunter_haunts_for_its_thief_and_its_owner_controls_the_exile_trigger()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([ACT_OF_TREASON]).mana_pool(mana![2, R]).battlefield([GRIZZLY_BEARS]),
        P2.battlefield([BLIND_HUNTER]).hand([MURDER, MURDER]).mana_pool(mana![1, B, B, 1, B, B]),
    ]);
    let [treason] = game.player(p1).cards_in(HAND).exactly::<1>(ACT_OF_TREASON)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [hunter] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(BLIND_HUNTER)?;
    let [murder_hunter, murder_bears] = game.player(p2).cards_in(HAND).exactly::<2>(MURDER)?;
    game.play([
        p1.cast(treason).targeting(hunter).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.tick();
    game.tick();
    game.play([
        p1.pass_priority(),
        p2.cast(murder_hunter).targeting(hunter).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(game.moved(hunter).to(GRAVEYARD).of(p2));
    game.play([TestPlayerActions::of(p1).targeting(bears)])?;
    let [hunter_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(BLIND_HUNTER)?;
    let [murder_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(MURDER)?;
    game.play([p2.arrange_graveyard([hunter_buried, murder_buried])])?;
    for _ in 0..20 {
        if game.stack().count() == 0 {
            break;
        }
        game.pass_priority()?;
    }
    assert!(
        game.player(p2).cards_in(EXILE).has(BLIND_HUNTER),
        "702.55a: the stolen Hunter is exiled haunting the thief's chosen creature"
    );
    if game.priority_player() == Some(p1.id) {
        game.pass_priority()?;
    }
    game.play([
        p2.cast(murder_bears).targeting(bears).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(game.moved(bears).to(GRAVEYARD).of(p1));
    game.play([TestPlayerActions::of(p2).targeting(p1)])?;
    for _ in 0..20 {
        if game.stack().count() == 0 {
            break;
        }
        game.pass_priority()?;
    }
    assert_eq!(
        game.life(p1),
        18,
        "108.4a: in exile the owner controls the trigger"
    );
    assert_eq!(
        game.life(p2),
        22,
        "108.4a: in exile the owner controls the trigger"
    );
    Ok(())
}

#[test]
fn a_token_blind_hunter_dies_without_haunting() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([BLIND_HUNTER]).hand([REPLICATION_TECHNIQUE]).mana_pool(mana![4, U]),
        P2.battlefield([GRIZZLY_BEARS, FOREST]).hand([MURDER]).mana_pool(mana![1, B, B]),
    ]);
    let [real_hunter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BLIND_HUNTER)?;
    let [technique] = game.player(p1).cards_in(HAND).exactly::<1>(REPLICATION_TECHNIQUE)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [forest] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
    let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
    game.play([
        p1.cast(technique).targeting(real_hunter).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([p1.accept()])?;
    game.play([
        p1.accept(),
        TestPlayerActions::of(p1).targeting(real_hunter),
        p2.accept(),
        TestPlayerActions::of(p2).targeting(forest),
    ])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    let hunters = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(BLIND_HUNTER)?;
    let token_hunter = hunters
        .iter()
        .find(|hunter| game.has::<cards::Token>(**hunter))
        .copied()
        .expect("the token Hunter");
    game.play([TestPlayerActions::of(p1).targeting(p2)])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([
        p1.pass_priority(),
        p2.cast(murder).targeting(token_hunter).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(
        !game.card(token_hunter).is_in(BATTLEFIELD).of(p1),
        "704.5d: the token ceases to exist"
    );
    game.play([TestPlayerActions::of(p1).targeting(bears)])?;
    for _ in 0..20 {
        if game.stack().count() == 0 {
            break;
        }
        game.pass_priority()?;
    }
    assert!(
        game.player(p1).cards_in(EXILE).has_no(BLIND_HUNTER),
        "702.55a: a token cannot be exiled haunting a creature"
    );
    assert!(game.card(real_hunter).is_in(BATTLEFIELD).of(p1));
    assert!(game.card(bears).is_in(BATTLEFIELD).of(p2));
    Ok(())
}

#[test]
fn a_countered_cry_of_contrition_does_not_trigger_haunt() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([CRY_OF_CONTRITION]).mana_pool(mana![B]).battlefield([GRIZZLY_BEARS]),
        P2.hand([GRIZZLY_BEARS, CANCEL]).mana_pool(mana![1, U, U]),
    ]);
    let [cry] = game.player(p1).cards_in(HAND).exactly::<1>(CRY_OF_CONTRITION)?;
    let [discarded_bears] = game.player(p2).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
    let [cancel] = game.player(p2).cards_in(HAND).exactly::<1>(CANCEL)?;
    game.play([p1.cast(cry).targeting(p2).pass_priority()])?;
    let [cry_on_stack] = game.stack().exactly::<1>(CRY_OF_CONTRITION)?;
    game.play([
        p2.cast(cancel).targeting(cry_on_stack).pass_priority(),
        p1.pass_priority(),
    ])?;
    game.pass_priority_all()?;
    assert!(
        game.moved(cry).to(GRAVEYARD).of(p1),
        "701.6a: countered spell"
    );
    assert!(
        game.player(p1).cards_in(EXILE).has_no(CRY_OF_CONTRITION),
        "702.55a: put into a graveyard by being countered is not during its resolution"
    );
    assert!(game.player(p2).cards_in(HAND).has(GRIZZLY_BEARS));
    assert_eq!(game.trigger_sources().len(), 0);
    let _ = discarded_bears;
    Ok(())
}

#[test]
fn cry_of_contrition_stays_in_the_graveyard_when_no_creature_can_be_targeted() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([CRY_OF_CONTRITION]).mana_pool(mana![B]),
        P2.hand([GRIZZLY_BEARS]),
    ]);
    let [cry] = game.player(p1).cards_in(HAND).exactly::<1>(CRY_OF_CONTRITION)?;
    let [discarded_bears] = game.player(p2).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([
        p1.cast(cry).targeting(p2).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.pass_priority_all()?;
    assert!(game.moved(discarded_bears).to(GRAVEYARD).of(p2));
    assert!(
        game.player(p1).cards_in(GRAVEYARD).has(CRY_OF_CONTRITION),
        "603.3d: no legal haunt target, so the ability is removed and the card stays"
    );
    assert!(game.player(p1).cards_in(EXILE).has_no(CRY_OF_CONTRITION));
    assert_eq!(game.trigger_sources().len(), 0);
    Ok(())
}

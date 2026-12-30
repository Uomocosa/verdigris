use crate::BATTLEFIELD;
use crate::EXILE;
use crate::HAND;
use crate::LIBRARY;
use crate::cards;
use crate::mana;
use crate::testing::*;
use crate::zones;
use bevy::prelude::Entity;

const FACE_DOWN: magic_vocabulary::terms::Designation = magic_vocabulary::FACE_DOWN;

#[test]
fn hideaway_exiles_one_looked_at_card_face_down_and_puts_the_rest_on_the_bottom() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::builder().seed(7).players([
        P1.hand([WATCHER_FOR_TOMORROW]).mana_pool(mana![1, U]).library([
            LIGHTNING_BOLT,
            GRIZZLY_BEARS,
            MOUNTAIN,
            FOREST,
            ISLAND,
        ]),
        P2,
    ]);
    let [watcher] = game.player(p1).cards_in(HAND).exactly::<1>(WATCHER_FOR_TOMORROW)?;
    let [bolt] = game.player(p1).cards_in(LIBRARY).exactly::<1>(LIGHTNING_BOLT)?;

    game.play([p1.cast(watcher).pass_priority(), p2.pass_priority()])?;
    for _ in 0..100 {
        if game.pending_choice().is_some() {
            break;
        }
        game.pass_priority()?;
    }
    assert!(
        game.pending_choice().is_some(),
        "702.75a: look at the top 4, exile one of them"
    );
    game.play([p1.choose([bolt])])?;
    game.tick();

    let [exiled] = game.player(p1).cards_in(EXILE).exactly::<1>(LIGHTNING_BOLT)?;
    assert!(
        game.get::<cards::Designations>(*exiled).is_some_and(|held| held.contains(FACE_DOWN)),
        "702.75a: exiled face down (406.3)"
    );
    let [watcher_now] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WATCHER_FOR_TOMORROW)?;
    assert_eq!(
        game.get::<cards::ExileLink>(*exiled),
        Some(cards::ExileLink {
            source: *watcher_now,
            pair: magic_vocabulary::terms::LinkPair(0),
        }),
        "607.2a/702.75a: the exile recorded its link to the permanent that exiled it, \
         whose controller may look"
    );
    assert!(
        game.is_tapped(watcher_now),
        "702.75b: Watcher for Tomorrow enters tapped (errata to Hideaway 4)"
    );
    let library = game.zone_entity(p1, LIBRARY).expect("p1 library");
    let remaining = game.with_query::<&zones::ZoneContents, Vec<Entity>>(|contents| {
        contents.get(library).map_or_default(|cards| cards.iter().copied().collect())
    });
    let names: Vec<String> = remaining
        .iter()
        .map(|card| {
            game.get::<cards::CardDefinition>(*card)
                .map_or_default(|definition| definition.name.as_str().to_owned())
        })
        .collect();
    assert_eq!(
        names.len(),
        4,
        "702.75a: the rest on the bottom, got {names:?}"
    );
    assert_eq!(
        names.first().map(String::as_str),
        Some("Island"),
        "702.75a: the unlooked-at card stays on top, the rest went to the bottom"
    );
    assert!(names.contains(&"Grizzly Bears".to_string()));
    assert!(names.contains(&"Mountain".to_string()));
    assert!(names.contains(&"Forest".to_string()));
    assert!(!names.contains(&"Lightning Bolt".to_string()));
    Ok(())
}

#[test]
fn cards_exiled_with_goes_to_its_owners_hand_when_the_hideaway_permanent_leaves() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::builder().seed(7).players([
        P1.hand([WATCHER_FOR_TOMORROW]).mana_pool(mana![1, U]).library([
            GRIZZLY_BEARS,
            MOUNTAIN,
            FOREST,
            ISLAND,
        ]),
        P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
    ]);
    let [watcher] = game.player(p1).cards_in(HAND).exactly::<1>(WATCHER_FOR_TOMORROW)?;
    let [bears] = game.player(p1).cards_in(LIBRARY).exactly::<1>(GRIZZLY_BEARS)?;
    let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;

    game.play([p1.cast(watcher).pass_priority(), p2.pass_priority()])?;
    for _ in 0..100 {
        if game.pending_choice().is_some() {
            break;
        }
        game.pass_priority()?;
    }
    game.play([p1.choose([bears])])?;
    game.tick();
    let [watcher_now] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WATCHER_FOR_TOMORROW)?;

    game.play([
        p1.pass_priority(),
        p2.cast(bolt).targeting(watcher_now).pass_priority(),
        p1.pass_priority(),
    ])?;
    for _ in 0..100 {
        if game.player(p1).cards_in(HAND).has(GRIZZLY_BEARS) {
            break;
        }
        game.pass_priority()?;
    }
    assert!(game.moved(watcher_now).to(crate::GRAVEYARD).of(p1));
    assert!(
        game.player(p1).cards_in(HAND).has(GRIZZLY_BEARS),
        "Watcher for Tomorrow: when it leaves, put the exiled card into its owner's hand"
    );
    Ok(())
}

#[test]
fn hideaway_with_fewer_than_n_cards_in_the_library_exiles_one_of_them() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([WATCHER_FOR_TOMORROW]).mana_pool(mana![1, U]).library([LIGHTNING_BOLT]),
        P2,
    ]);
    let [watcher] = game.player(p1).cards_in(HAND).exactly::<1>(WATCHER_FOR_TOMORROW)?;
    let [bolt] = game.player(p1).cards_in(LIBRARY).exactly::<1>(LIGHTNING_BOLT)?;

    game.play([p1.cast(watcher).pass_priority(), p2.pass_priority()])?;
    for _ in 0..100 {
        if game.pending_choice().is_some() {
            break;
        }
        game.pass_priority()?;
    }
    assert!(
        game.pending_choice().is_some(),
        "702.75a: look at the top card"
    );
    game.play([p1.choose([bolt])])?;
    game.tick();

    let [exiled] = game.player(p1).cards_in(EXILE).exactly::<1>(LIGHTNING_BOLT)?;
    assert!(
        game.get::<cards::Designations>(*exiled).is_some_and(|held| held.contains(FACE_DOWN)),
        "702.75a: exiled face down"
    );
    let library = game.zone_entity(p1, LIBRARY).expect("p1 library");
    let remaining = game.with_query::<&zones::ZoneContents, Vec<Entity>>(|contents| {
        contents.get(library).map_or_default(|cards| cards.iter().copied().collect())
    });
    assert_eq!(
        remaining.len(),
        0,
        "702.75a: nothing left to put on the bottom"
    );
    Ok(())
}

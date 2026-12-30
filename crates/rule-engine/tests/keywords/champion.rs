use bevy::prelude::Entity;

use crate::BATTLEFIELD;
use crate::EXILE;
use crate::GRAVEYARD;
use crate::HAND;
use crate::ORDER_TRIGGERS;
use crate::actions;
use crate::cards;
use crate::cost;
use crate::mana;
use crate::pt;
use crate::testing::*;
use magic_vocabulary::card;
use magic_vocabulary::prelude::{FAERIE, champion, creature, subtype, whenever};
use magic_vocabulary::{CHAMPIONED, YOU};

#[test]
fn champion_exiles_another_creature_you_control_and_returns_it_when_it_leaves() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([CHANGELING_HERO]).mana_pool(mana![4, W]).battlefield([
            GRIZZLY_BEARS,
            WATCHWOLF,
            SOUL_WARDEN,
        ]),
        P2.hand([MURDER]).mana_pool(mana![1, B, B]),
    ]);
    let [hero_card] = game.player(p1).cards_in(HAND).exactly::<1>(CHANGELING_HERO)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;
    let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
    game.play([p1.cast(hero_card).pass_priority(), p2.pass_priority()])?;
    let Some(actions::Choice::Pick(order)) =
        game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
    else {
        panic!("expected P1 to order the Hero's two triggers");
    };
    assert_eq!(order.id, ORDER_TRIGGERS);
    let instances: Vec<Entity> = order.fixed().unwrap().iter().copied().collect();
    game.play([p1.order_triggers([instances[0], instances[1]])])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(game.target_choice().is_none());
    game.play([p1.accept()])?;
    game.play([p1.choose([bears])])?;
    assert!(game.moved(bears).to(EXILE).of(p1));
    assert!(game.card(wolf).is_in(BATTLEFIELD).of(p1));
    let [hero] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CHANGELING_HERO)?;
    game.play([
        p1.pass_priority(),
        p2.cast(murder).targeting(hero).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(game.moved(hero).to(GRAVEYARD).of(p1));
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(game.moved(bears).to(BATTLEFIELD).of(p1));
    assert!(game.card(wolf).is_in(BATTLEFIELD).of(p1));
    Ok(())
}

#[test]
fn champion_declining_to_exile_sacrifices_the_hero() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([CHANGELING_HERO]).mana_pool(mana![4, W]).battlefield([GRIZZLY_BEARS]),
        P2,
    ]);
    let [hero_card] = game.player(p1).cards_in(HAND).exactly::<1>(CHANGELING_HERO)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(hero_card).pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.decline()])?;
    assert!(game.moved(hero_card).to(GRAVEYARD).of(p1));
    assert!(game.card(bears).is_in(BATTLEFIELD).of(p1));
    assert!(game.player(p1).cards_in(EXILE).has_no(GRIZZLY_BEARS));
    Ok(())
}

#[test]
fn champion_with_nothing_to_exile_sacrifices_the_hero_without_a_may() -> TestResult {
    let (mut game, [p1, p2]) =
        MockGame::new([P1.hand([CHANGELING_HERO]).mana_pool(mana![4, W]), P2]);
    let [hero_card] = game.player(p1).cards_in(HAND).exactly::<1>(CHANGELING_HERO)?;
    game.play([p1.cast(hero_card).pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(
        game.app
            .world()
            .get_resource::<actions::PendingChoice>()
            .is_some_and(|pending| pending.is_none()),
        "118.12a: with nothing to exile, no may is offered and the Hero is sacrificed"
    );
    assert!(game.moved(hero_card).to(GRAVEYARD).of(p1));
    assert_eq!(game.player(p1).cards_in(BATTLEFIELD).count(), 0);
    Ok(())
}

#[test]
fn champion_nothing_returns_when_the_hero_leaves_before_its_enter_ability_resolves() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([CHANGELING_HERO]).mana_pool(mana![4, W]).battlefield([GRIZZLY_BEARS]),
        P2.hand([MURDER]).mana_pool(mana![1, B, B]),
    ]);
    let [hero_card] = game.player(p1).cards_in(HAND).exactly::<1>(CHANGELING_HERO)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
    game.play([p1.cast(hero_card).pass_priority(), p2.pass_priority()])?;
    let [hero] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CHANGELING_HERO)?;
    game.play([
        p1.pass_priority(),
        p2.cast(murder).targeting(hero).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(game.moved(hero).to(GRAVEYARD).of(p1));
    for _ in 0..30 {
        if game.pending_choice().is_some() {
            break;
        }
        game.pass_priority_all()?;
        game.tick();
    }
    game.play([p1.accept()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(game.moved(bears).to(EXILE).of(p1));
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(game.player(p1).cards_in(BATTLEFIELD).has_no(GRIZZLY_BEARS));
    Ok(())
}

#[test]
fn champion_each_of_two_heroes_returns_only_its_own_exiled_creature() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([CHANGELING_HERO, CHANGELING_HERO])
            .mana_pool(mana![4, W, 4, W])
            .battlefield([GRIZZLY_BEARS, WATCHWOLF]),
        P2.hand([MURDER, MURDER]).mana_pool(mana![1, B, B, 1, B, B]),
    ]);
    let [first_hero_card, second_hero_card] =
        game.player(p1).cards_in(HAND).exactly::<2>(CHANGELING_HERO)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;
    let [first_murder, second_murder] = game.player(p2).cards_in(HAND).exactly::<2>(MURDER)?;
    game.play([p1.cast(first_hero_card).pass_priority(), p2.pass_priority()])?;
    let [first_hero] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CHANGELING_HERO)?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.accept()])?;
    game.play([p1.choose([bears])])?;
    assert!(game.moved(bears).to(EXILE).of(p1));
    game.play([
        p1.cast(second_hero_card).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.accept()])?;
    game.play([p1.choose([wolf])])?;
    assert!(game.moved(wolf).to(EXILE).of(p1));
    let heroes = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(CHANGELING_HERO)?;
    let hero_1 = first_hero;
    let hero_2 = heroes.iter().find(|hero| **hero != first_hero).copied().expect("the second Hero");
    game.play([
        p1.pass_priority(),
        p2.cast(first_murder).targeting(hero_1).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(game.moved(hero_1).to(GRAVEYARD).of(p1));
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    let bears_back = game.moved(bears).to(BATTLEFIELD).of(p1);
    let wolf_back = game.moved(wolf).to(BATTLEFIELD).of(p1);
    assert!(
        bears_back ^ wolf_back,
        "only the murdered Hero's card returns: bears_back={bears_back} wolf_back={wolf_back}"
    );
    game.play([
        p1.pass_priority(),
        p2.cast(second_murder).targeting(hero_2).pass_priority(),
        p1.pass_priority(),
    ])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(game.moved(bears).to(BATTLEFIELD).of(p1));
    assert!(game.moved(wolf).to(BATTLEFIELD).of(p1));
    Ok(())
}

#[test]
fn champion_returns_a_stolen_creature_under_its_owners_control() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([ACT_OF_TREASON, CHANGELING_HERO]).mana_pool(mana![2, R, 4, W]),
        P2.battlefield([GRIZZLY_BEARS]).hand([MURDER]).mana_pool(mana![1, B, B]),
    ]);
    let [treason] = game.player(p1).cards_in(HAND).exactly::<1>(ACT_OF_TREASON)?;
    let [hero_card] = game.player(p1).cards_in(HAND).exactly::<1>(CHANGELING_HERO)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
    game.play([
        p1.cast(treason).targeting(bears).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.tick();
    game.tick();
    game.play([p1.cast(hero_card).pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.accept()])?;
    assert!(game.moved(bears).to(EXILE).of(p2));
    let [hero] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CHANGELING_HERO)?;
    game.play([
        p1.pass_priority(),
        p2.cast(murder).targeting(hero).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(game.moved(hero).to(GRAVEYARD).of(p1));
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(game.moved(bears).to(BATTLEFIELD).of(p2));
    assert!(game.player(p1).cards_in(BATTLEFIELD).has_no(GRIZZLY_BEARS));
    Ok(())
}

const TEST_CHAMPIONED_FAERIE_WATCHER: Card = Card {
    name: TestCardName("Test Championed Faerie Watcher"),
    definition: || {
        card! {
            cards::creature("Test Championed Faerie Watcher", cost![1, U], pt!(2, 2));
            champion(creature() & subtype(FAERIE)),
            whenever((creature() & subtype(FAERIE)).provided(CHAMPIONED), |_| {
                YOU.gain_life(1)
            }),
        }
    },
};

#[test]
fn a_faerie_championed_with_this_creature_triggers_it_but_a_journey_exile_does_not() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([TEST_CHAMPIONED_FAERIE_WATCHER, JOURNEY_TO_NOWHERE])
            .mana_pool(mana![1, U, 1, W])
            .battlefield([LATCHKEY_FAERIE]),
        P2.battlefield([LATCHKEY_FAERIE]),
    ]);
    let [watcher_card] =
        game.player(p1).cards_in(HAND).exactly::<1>(TEST_CHAMPIONED_FAERIE_WATCHER)?;
    let [journey_card] = game.player(p1).cards_in(HAND).exactly::<1>(JOURNEY_TO_NOWHERE)?;
    let [own_faerie] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LATCHKEY_FAERIE)?;
    let [other_faerie] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(LATCHKEY_FAERIE)?;
    game.play([p1.cast(watcher_card).pass_priority(), p2.pass_priority()])?;
    for _ in 0..30 {
        if game.pending_choice().is_some() {
            break;
        }
        game.pass_priority_all()?;
        game.tick();
    }
    game.play([p1.accept()])?;
    game.tick();
    game.tick();
    assert!(game.moved(own_faerie).to(EXILE).of(p1));
    for _ in 0..30 {
        if game.stack().count() == 0 && game.pending_choice().is_none() {
            break;
        }
        game.pass_priority_all()?;
        game.tick();
    }
    assert_eq!(
        game.life(p1),
        21,
        "702.72c: its own champion exile triggers it"
    );
    game.play([p1.cast(journey_card).pass_priority(), p2.pass_priority()])?;
    let [journey] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(JOURNEY_TO_NOWHERE)?;
    let _ = journey;
    game.play([
        TestPlayerActions::of(p1).targeting(other_faerie).pass_priority(),
        p2.pass_priority(),
    ])?;
    assert!(game.moved(other_faerie).to(EXILE).of(p2));
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert_eq!(
        game.life(p1),
        21,
        "702.72c: a Faerie exiled by Journey to Nowhere is not championed with it"
    );
    Ok(())
}

#[test]
fn mistbind_clique_taps_all_lands_the_target_player_controls() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([MISTBIND_CLIQUE]).mana_pool(mana![3, U]).battlefield([BITTERBLOSSOM, FOREST]),
        P2.battlefield([FOREST, FOREST]),
    ]);
    let [clique_card] = game.player(p1).cards_in(HAND).exactly::<1>(MISTBIND_CLIQUE)?;
    let [own_faerie] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BITTERBLOSSOM)?;
    let [own_forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
    let [foe_forest_1, foe_forest_2] =
        game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(FOREST)?;
    game.play([p1.cast(clique_card).pass_priority(), p2.pass_priority()])?;
    for _ in 0..30 {
        if game.pending_choice().is_some() {
            break;
        }
        game.pass_priority_all()?;
        game.tick();
    }
    game.play([p1.accept()])?;
    game.tick();
    game.tick();
    assert!(game.moved(own_faerie).to(EXILE).of(p1));
    for _ in 0..30 {
        if game.pending_choice().is_some() {
            break;
        }
        game.pass_priority_all()?;
        game.tick();
    }
    game.play([
        TestPlayerActions::of(p1).targeting(p2).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(
        game.is_tapped(foe_forest_1),
        "702.72c trigger taps the target player's lands"
    );
    assert!(
        game.is_tapped(foe_forest_2),
        "702.72c trigger taps the target player's lands"
    );
    assert!(
        !game.is_tapped(own_forest),
        "the other player's lands stay untapped"
    );
    Ok(())
}

#[test]
fn mistbind_clique_only_the_championing_clique_triggers_for_its_own_champion_exile() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([MISTBIND_CLIQUE]).mana_pool(mana![3, U]).battlefield([
            MISTBIND_CLIQUE,
            LATCHKEY_FAERIE,
            FOREST,
        ]),
        P2.battlefield([FOREST, FOREST]),
    ]);
    let [clique_card] = game.player(p1).cards_in(HAND).exactly::<1>(MISTBIND_CLIQUE)?;
    let [own_faerie] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LATCHKEY_FAERIE)?;
    let [own_forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
    let [foe_forest_1, foe_forest_2] =
        game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(FOREST)?;
    game.play([p1.cast(clique_card).pass_priority(), p2.pass_priority()])?;
    for _ in 0..30 {
        if game.pending_choice().is_some() {
            break;
        }
        game.pass_priority_all()?;
        game.tick();
    }
    game.play([p1.accept()])?;
    game.tick();
    game.tick();
    game.play([p1.choose([own_faerie])])?;
    game.tick();
    game.tick();
    assert!(game.moved(own_faerie).to(EXILE).of(p1));
    let mut land_tap_triggers = 0usize;
    for _ in 0..30 {
        match game.pending_choice() {
            Some(actions::Choice::Pick(order)) if order.id == ORDER_TRIGGERS => {
                let instances: Vec<Entity> = order.fixed().unwrap().iter().copied().collect();
                game.play([p1.order_triggers([instances[0], instances[1]])])?;
            }
            Some(_) if game.target_choice().is_some() => {
                land_tap_triggers += 1;
                game.play([
                    TestPlayerActions::of(p1).targeting(p2).pass_priority(),
                    p2.pass_priority(),
                ])?;
                game.tick();
                continue;
            }
            Some(_) => break,
            None => {}
        }
        game.pass_priority_all()?;
        game.tick();
        if game.pending_choice().is_none() && game.stack().count() == 0 && land_tap_triggers > 0 {
            break;
        }
    }
    assert_eq!(
        land_tap_triggers, 1,
        "Mistbind Clique: 'When a Faerie is championed with this creature' triggers only for the Cliques whose own champion ability exiled the Faerie"
    );
    assert!(game.is_tapped(foe_forest_1));
    assert!(game.is_tapped(foe_forest_2));
    assert!(!game.is_tapped(own_forest));
    Ok(())
}

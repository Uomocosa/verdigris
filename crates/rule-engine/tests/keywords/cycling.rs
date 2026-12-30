use crate::actions;
use crate::cards;
use crate::events;
use crate::mana;
use crate::rules;
use crate::stack;
use crate::testing::*;
use crate::zones;
use crate::{BATTLEFIELD, GRAVEYARD, HAND, LIBRARY};
use bevy::prelude::Entity;
use magic_vocabulary::terms;

#[test]
fn cycling_from_hand_discards_itself_as_a_cost_and_draws_a_card() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([SECLUDED_STEPPE]).library([GRIZZLY_BEARS]).mana_pool(mana![W]),
        P2,
    ]);
    let [steppe] = game.player(p1).cards_in(HAND).exactly::<1>(SECLUDED_STEPPE)?;
    let [bears] = game.player(p1).cards_in(LIBRARY).exactly::<1>(GRIZZLY_BEARS)?;

    game.play([p1.activate_ability(steppe.activated_ability())])?;
    game.tick();

    assert!(game.last_rejection().is_none());
    assert!(game.stack().has_trigger(SECLUDED_STEPPE.trigger()));
    assert!(game.moved(steppe).to(GRAVEYARD).of(p1));
    assert!(game.card(bears).is_in(LIBRARY).of(p1));
    assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
    let [ability] = game.stack().exactly_trigger::<1>(SECLUDED_STEPPE.trigger())?;
    assert!(game.get::<stack::UnpaidCost>(ability).is_none());

    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.tick();
    game.tick();

    assert!(game.stack().is_empty());
    assert!(game.moved(bears).to(HAND).of(p1));
    Ok(())
}

#[test]
fn cycling_cannot_be_activated_from_the_battlefield() -> TestResult {
    let (mut game, [p1, _p2]) =
        MockGame::new([P1.battlefield([SECLUDED_STEPPE]).mana_pool(mana![W]), P2]);
    let [steppe] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SECLUDED_STEPPE)?;

    game.act(
        p1,
        actions::Action::ActivateAbility {
            source: steppe.into(),
            ability: terms::AbilityIndex(0),
        },
    )?;

    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotActivateAbility {
            permanent: steppe.into()
        })
    );
    assert!(game.stack().is_empty());
    Ok(())
}

#[test]
fn mountaincycling_discards_itself_and_puts_a_mountain_from_the_library_into_hand() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::builder().seed(7).players([
        P1.hand([BEDHEAD_BEASTIE]).library([MOUNTAIN, MOUNTAIN, GRIZZLY_BEARS]).mana_pool(mana![2]),
        P2,
    ]);
    let [beastie] = game.player(p1).cards_in(HAND).exactly::<1>(BEDHEAD_BEASTIE)?;
    let [chosen, other_mountain] = game.player(p1).cards_in(LIBRARY).exactly::<2>(MOUNTAIN)?;
    let [bears] = game.player(p1).cards_in(LIBRARY).exactly::<1>(GRIZZLY_BEARS)?;

    game.play([p1.activate_ability(beastie.activated_ability())])?;
    game.tick();
    assert!(game.moved(beastie).to(GRAVEYARD).of(p1));
    assert!(game.stack().has_trigger(BEDHEAD_BEASTIE.trigger()));
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.tick();
    game.tick();

    game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
    assert!(
        game.last_rejection().is_some(),
        "a non-Mountain cannot be found: {:?}",
        game.last_rejection()
    );
    game.act(p1, actions::Action::Choose(vec![chosen.into()]))?;
    game.tick();
    game.tick();

    assert!(game.moved(chosen).to(HAND).of(p1));
    assert!(
        game.did_rows::<events::Reveal>().iter().any(|row| {
            row.arg == *events::Reveal::CARDS
                && row.value == frogmyr::Value::Entity(chosen.to_bits())
        }),
        "702.29e: 'search your library for a mountain card, reveal it, and put it into your hand'"
    );
    assert!(game.card(other_mountain).is_in(LIBRARY).of(p1));
    assert!(game.card(bears).is_in(LIBRARY).of(p1));
    assert!(game.moved(beastie).to(GRAVEYARD).of(p1));

    assert!(
        !game.did_rows::<events::Shuffle>().is_empty(),
        "701.24: a shuffle happened"
    );
    let library = game.zone_entity(p1, LIBRARY).expect("p1 library");
    let order = game.with_query::<&zones::ZoneContents, Vec<Entity>>(|contents| {
        contents.get(library).map_or_default(|cards| cards.iter().copied().collect())
    });
    let mut expected = vec![Entity::from(other_mountain), Entity::from(bears)];
    let mut rng = rules::GameRng::seeded(7);
    for i in (1..expected.len()).rev() {
        let j = rng.next_below(i + 1);
        expected.swap(i, j);
    }
    assert_eq!(order, expected, "701.24a: the order is what the seed gives");

    let (mut game2, [p1b, p2b]) = MockGame::builder().seed(7).players([
        P1.hand([BEDHEAD_BEASTIE]).library([MOUNTAIN, MOUNTAIN, GRIZZLY_BEARS]).mana_pool(mana![2]),
        P2,
    ]);
    let [beastieb] = game2.player(p1b).cards_in(HAND).exactly::<1>(BEDHEAD_BEASTIE)?;
    let [chosenb, otherb] = game2.player(p1b).cards_in(LIBRARY).exactly::<2>(MOUNTAIN)?;
    let [bearsb] = game2.player(p1b).cards_in(LIBRARY).exactly::<1>(GRIZZLY_BEARS)?;
    game2.play([p1b.activate_ability(beastieb.activated_ability())])?;
    game2.tick();
    game2.play([p1b.pass_priority(), p2b.pass_priority()])?;
    game2.tick();
    game2.tick();
    game2.act(p1b, actions::Action::Choose(vec![chosenb.into()]))?;
    game2.tick();
    game2.tick();
    let libraryb = game2.zone_entity(p1b, LIBRARY).expect("p1 library");
    let orderb = game2.with_query::<&zones::ZoneContents, Vec<Entity>>(|contents| {
        contents.get(libraryb).map_or_default(|cards| cards.iter().copied().collect())
    });
    let tags = |order: Vec<Entity>, mountain: Entity, bear: Entity| -> Vec<&'static str> {
        order
            .iter()
            .map(|e| {
                if *e == mountain {
                    "mountain"
                } else if *e == bear {
                    "bears"
                } else {
                    "other"
                }
            })
            .collect()
    };
    assert_eq!(
        tags(orderb, Entity::from(otherb), Entity::from(bearsb)),
        tags(order, Entity::from(other_mountain), Entity::from(bears)),
        "the same seed gives the same shuffle in a second game"
    );
    Ok(())
}

#[test]
fn mountaincycling_may_find_nothing_even_though_a_mountain_is_in_the_library() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([BEDHEAD_BEASTIE]).library([MOUNTAIN]).mana_pool(mana![2]),
        P2,
    ]);
    let [beastie] = game.player(p1).cards_in(HAND).exactly::<1>(BEDHEAD_BEASTIE)?;
    let [mountain] = game.player(p1).cards_in(LIBRARY).exactly::<1>(MOUNTAIN)?;

    game.play([p1.activate_ability(beastie.activated_ability())])?;
    game.tick();
    assert!(game.moved(beastie).to(GRAVEYARD).of(p1));
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.tick();
    game.tick();
    game.act(p1, actions::Action::Choose(Vec::new()))?;
    game.tick();
    game.tick();

    assert!(game.card(mountain).is_in(LIBRARY).of(p1));
    assert!(!game.card(mountain).is_in(HAND).of(p1));
    assert!(game.moved(beastie).to(GRAVEYARD).of(p1));
    assert!(game.stack().is_empty());
    assert!(
        !game.did_rows::<events::Shuffle>().is_empty(),
        "701.24e: a shuffle of a one-card library still happens"
    );
    Ok(())
}

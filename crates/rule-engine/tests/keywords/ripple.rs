use crate::GRAVEYARD;
use crate::HAND;
use crate::LIBRARY;
use crate::actions;
use crate::cards;
use crate::mana;
use crate::testing::*;
use crate::zones;
use bevy::prelude::Entity;

#[test]
fn ripple_casts_two_revealed_cards_with_the_same_name_without_paying() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([SURGING_FLAME]).mana_pool(mana![1, R]).library([
            SURGING_FLAME,
            MOUNTAIN,
            SURGING_FLAME,
            FOREST,
            GRIZZLY_BEARS,
        ]),
        P2,
    ]);
    let [flame] = game.player(p1).cards_in(HAND).exactly::<1>(SURGING_FLAME)?;
    let [top_flame, second_flame] =
        game.player(p1).cards_in(LIBRARY).exactly::<2>(SURGING_FLAME)?;

    game.play([
        p1.cast(flame).targeting(p2).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.tick();
    game.play([p1.accept()])?;
    game.act(
        p1,
        actions::Action::Choose(vec![top_flame.into(), second_flame.into()]),
    )?;
    for _ in 0..40 {
        if game.target_choice().is_some() {
            break;
        }
        game.tick();
    }
    assert!(
        game.target_choice().is_some(),
        "702.60a: the first rippled card's target is asked"
    );
    game.act(p1, actions::Action::Choose(vec![p2.into()]))?;
    for _ in 0..40 {
        if game.target_choice().is_some() {
            break;
        }
        game.tick();
    }
    assert!(
        game.target_choice().is_some(),
        "702.60a: the second rippled card's target is asked too"
    );
    game.act(p1, actions::Action::Choose(vec![p2.into()]))?;
    game.tick();
    assert_eq!(
        game.stack().count(),
        3,
        "original and both rippled Surging Flames on the stack"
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
        names,
        vec!["Grizzly Bears", "Mountain", "Forest"],
        "702.60a: both matching cards were cast, so only the non-matching revealed cards go on the bottom"
    );

    let Some(actions::Choice::Pick(choice)) =
        game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
    else {
        panic!("expected P1 to be asked to order their triggers");
    };
    let instances: Vec<Entity> = choice.fixed().unwrap().iter().copied().collect();
    assert_eq!(instances.len(), 2, "both rippled spells trigger ripple");
    game.play([p1.order_triggers([instances[0], instances[1]])])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.tick();
    game.play([p1.decline()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.tick();
    game.play([p1.decline()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.tick();
    assert_eq!(game.life(p2), 18);
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.tick();
    assert_eq!(game.life(p2), 16);
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.tick();
    assert_eq!(game.life(p2), 14);
    assert!(game.moved(top_flame).to(GRAVEYARD).of(p1));
    assert!(game.moved(second_flame).to(GRAVEYARD).of(p1));
    assert!(game.moved(flame).to(GRAVEYARD).of(p1));
    Ok(())
}

#[test]
fn a_rippled_cast_returned_by_an_unpayable_increase_joins_the_cards_put_on_the_bottom() -> TestResult
{
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([SURGING_FLAME]).mana_pool(mana![1, R, 1]).library([
            SURGING_FLAME,
            MOUNTAIN,
            FOREST,
            ISLAND,
            GRIZZLY_BEARS,
        ]),
        P2.battlefield([THALIA_GUARDIAN_OF_THRABEN]),
    ]);
    let [flame] = game.player(p1).cards_in(HAND).exactly::<1>(SURGING_FLAME)?;
    let [top_flame] = game.player(p1).cards_in(LIBRARY).exactly::<1>(SURGING_FLAME)?;

    game.play([
        p1.cast(flame).targeting(p2).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.tick();
    game.play([p1.accept()])?;
    game.act(p1, actions::Action::Choose(vec![top_flame.into()]))?;
    game.act(p1, actions::Action::Choose(vec![p2.into()]))?;
    assert_eq!(
        game.life(p2),
        20,
        "118.9d: the rippled flame was not cast for free"
    );
    assert_eq!(
        game.stack().matching(SURGING_FLAME).len(),
        1,
        "only the original Surging Flame is on the stack"
    );
    assert!(
        game.last_rejection().is_some(),
        "118.9d/732.1: the unpayable increased cost returns the cast"
    );
    game.tick();
    game.tick();
    assert!(
        game.player(p1).cards_in(LIBRARY).has(SURGING_FLAME),
        "702.60a/732.1: a cast that was returned wasn't cast this way, so its card goes on the bottom with the rest"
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
        names,
        vec![
            "Grizzly Bears",
            "Surging Flame",
            "Mountain",
            "Forest",
            "Island"
        ],
        "702.60a: all revealed cards not cast this way go on the bottom in revealed order"
    );
    Ok(())
}

use crate::HAND;
use crate::actions;
use crate::counters;
use crate::mana;
use crate::stack;
use crate::testing::*;
use crate::{BATTLEFIELD, EXILE, GRAVEYARD, PLUS_ONE_PLUS_ONE};
use magic_vocabulary::terms;

#[test]
fn casting_ox_of_agonas_with_escape_exiles_eight_chosen_cards_and_enters_with_a_counter()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([MOUNTAIN])
            .hand([FOREST])
            .graveyard([
                OX_OF_AGONAS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
            ])
            .mana_pool(mana![R]),
        P2,
    ]);
    let [ox] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(OX_OF_AGONAS)?;
    let [mountain] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MOUNTAIN)?;
    let [_forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
    let bears = game.player(p1).cards_in(GRAVEYARD).exactly::<8>(GRIZZLY_BEARS)?;

    game.play([p1.cast_in_form(
        ox,
        terms::CastForm::Alternative(terms::KeywordId("702.138a/escape"), 0),
    )])?;
    game.play([p1.exile(bears)])?;
    game.play([p1.arrange_graveyard(bears)])?;
    game.play([p1.activate_ability(mountain.ability())])?;
    assert_eq!(game.mana_pool(p1), mana![]);
    game.player(p1).cards_in(EXILE).exactly::<8>(GRIZZLY_BEARS)?;
    game.player(p1).cards_in(GRAVEYARD).exactly::<0>(GRIZZLY_BEARS)?;
    let [on_stack] = game.stack().exactly::<1>(OX_OF_AGONAS)?;
    let alternative = game
        .app
        .world()
        .get::<stack::CastWithAlternativeCost>(*on_stack)
        .cloned()
        .expect("escaped cast should be marked with its alternative cost");
    assert_eq!(alternative.id, terms::KeywordId("702.138a/escape"));

    game.play([p1.pass_priority(), p2.pass_priority()])?;
    let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(OX_OF_AGONAS)?;
    let mut expected = counters::Counters::default();
    expected.add(PLUS_ONE_PLUS_ONE, 1);
    assert_eq!(game.get::<counters::Counters>(entered), Some(expected));
    assert_eq!(game.pt(entered), Some(crate::pt!(5, 3)));

    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.tick();
    game.tick();
    game.expect([P1
        .hand([GRIZZLY_BEARS; 3])
        .battlefield([MOUNTAIN, OX_OF_AGONAS])
        .exile([GRIZZLY_BEARS; 8])
        .graveyard([FOREST])])?;
    Ok(())
}

#[test]
fn casting_ox_of_agonas_without_escape_enters_without_a_counter() -> TestResult {
    let (mut game, [p1, p2]) =
        MockGame::new([P1.hand([OX_OF_AGONAS]).mana_pool(mana![3, R, R]), P2]);
    let [ox] = game.player(p1).cards_in(HAND).exactly::<1>(OX_OF_AGONAS)?;
    game.play([p1.cast(ox).pass_priority(), p2.pass_priority()])?;
    let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(OX_OF_AGONAS)?;
    assert_eq!(game.get::<counters::Counters>(entered), None);
    assert_eq!(game.pt(entered), Some(crate::pt!(4, 2)));
    Ok(())
}

#[test]
fn casting_ox_of_agonas_with_escape_and_fewer_than_eight_other_cards_returns_it_to_the_graveyard()
-> TestResult {
    let (mut game, [p1, ..]) = MockGame::new([
        P1.graveyard([
            OX_OF_AGONAS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
        ])
        .mana_pool(mana![3, R, R]),
        P2,
    ]);
    let [ox] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(OX_OF_AGONAS)?;
    let err = game
        .play([p1.cast_in_form(
            ox,
            terms::CastForm::Alternative(terms::KeywordId("702.138a/escape"), 0),
        )])
        .unwrap_err();
    let [ox_back] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(OX_OF_AGONAS)?;
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotPay {
            spell: ox_back.into()
        })
    );
    assert!(game.moved(ox).to(GRAVEYARD).of(p1));
    game.player(p1).cards_in(GRAVEYARD).exactly::<7>(GRIZZLY_BEARS)?;
    assert_eq!(game.mana_pool(p1), mana![3, R, R]);
    Ok(())
}

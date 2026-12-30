use crate::HAND;
use crate::actions;
use crate::cards;
use crate::cost;
use crate::mana;
use crate::stack;
use crate::testing::*;
use crate::{BATTLEFIELD, EXILE, GRAVEYARD};
use magic_vocabulary::card;
use magic_vocabulary::prelude::{MANA_COST, YOU, creature, one, pay, tap};
use magic_vocabulary::terms;

#[test]
fn casting_channeled_dragonfire_with_harmonize_tapping_a_two_power_creature_reduces_the_generic_cost()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS]).graveyard([CHANNELED_DRAGONFIRE]).mana_pool(mana![3, R, R]),
        P2,
    ]);
    let [dragonfire] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(CHANNELED_DRAGONFIRE)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast_in_form(
        dragonfire,
        terms::CastForm::Alternative(terms::KeywordId("702.180a/harmonize"), 0),
    )])?;
    game.play([TestPlayerActions::of(p1).targeting(p2)])?;
    game.play([p1.tap([bears])])?;
    assert_eq!(game.last_rejection(), None, "paying the harmonize cost");
    assert_eq!(
        game.mana_pool(p1),
        mana![],
        "{{5}}{{R}}{{R}} reduced by {{2}} for the tapped bears' power"
    );
    assert!(
        game.is_tapped(bears),
        "the creature tapped for harmonize stays tapped"
    );
    let [on_stack] = game.stack().exactly::<1>(CHANNELED_DRAGONFIRE)?;
    let alternative = game
        .app
        .world()
        .get::<stack::CastWithAlternativeCost>(*on_stack)
        .cloned()
        .expect("harmonize cast should be marked with its alternative cost");
    assert_eq!(alternative.id, terms::KeywordId("702.180a/harmonize"));
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert_eq!(game.life(p2), 18);
    assert!(game.moved(dragonfire).to(EXILE).of(p1));
    assert!(!game.card(dragonfire).is_in(GRAVEYARD).of(p1));
    Ok(())
}

const TEST_TAP_ALTERNATIVE: Card = Card {
    name: TestCardName("Test Tap Alternative"),
    definition: || {
        card! {
            cards::sorcery("Test Tap Alternative", cost![5, R, R]);
            magic_vocabulary::logic::Keyword::from_plain(
                terms::KeywordId("test/tap-alternative"),
                vec![YOU.may(pay(cost![3]) & tap(one(creature()))).rather_than(MANA_COST).into()],
            ),
        }
    },
};

#[test]
fn tapping_a_creature_for_a_non_harmonize_alternative_cost_reduces_nothing() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS]).hand([TEST_TAP_ALTERNATIVE]).mana_pool(mana![3]),
        P2,
    ]);
    let [spell] = game.player(p1).cards_in(HAND).exactly::<1>(TEST_TAP_ALTERNATIVE)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast_in_form(
        spell,
        terms::CastForm::Alternative(terms::KeywordId("test/tap-alternative"), 0),
    )])?;
    game.play([p1.tap([bears])])?;
    assert_eq!(
        game.last_rejection(),
        None,
        "paying the tap alternative cost"
    );
    assert_eq!(
        game.mana_pool(p1),
        mana![],
        "702.180a: only harmonize's tapped creature reduces; this cost is {{3}} in full"
    );
    assert!(game.is_tapped(bears));
    assert!(game.stack().has(TEST_TAP_ALTERNATIVE));
    Ok(())
}

#[test]
fn casting_channeled_dragonfire_with_harmonize_and_no_tapped_creature_pays_the_full_cost()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS]).graveyard([CHANNELED_DRAGONFIRE]).mana_pool(mana![5, R, R]),
        P2,
    ]);
    let [dragonfire] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(CHANNELED_DRAGONFIRE)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast_in_form(
        dragonfire,
        terms::CastForm::Alternative(terms::KeywordId("702.180a/harmonize"), 0),
    )])?;
    game.play([TestPlayerActions::of(p1).targeting(p2)])?;
    game.play([p1.tap([])])?;
    assert_eq!(
        game.last_rejection(),
        None,
        "paying the full harmonize cost"
    );
    assert_eq!(
        game.mana_pool(p1),
        mana![],
        "{{5}}{{R}}{{R}} with no creature tapped"
    );
    assert!(!game.is_tapped(bears));
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert_eq!(game.life(p2), 18);
    assert!(game.moved(dragonfire).to(EXILE).of(p1));
    Ok(())
}

#[test]
fn casting_channeled_dragonfire_with_harmonize_tapping_a_grown_creature_reduces_by_current_power_floored_at_zero()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([GIANT_GROWTH, GIANT_GROWTH])
            .battlefield([GRIZZLY_BEARS])
            .graveyard([CHANNELED_DRAGONFIRE])
            .mana_pool(mana![G, G, R, R]),
        P2,
    ]);
    let [growth_1, growth_2] = game.player(p1).cards_in(HAND).exactly::<2>(GIANT_GROWTH)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [dragonfire] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(CHANNELED_DRAGONFIRE)?;
    game.play([
        p1.cast(growth_1).targeting(bears),
        p1.cast(growth_2).targeting(bears).pass_priority(),
        p2.pass_priority(),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;
    game.tick();
    assert_eq!(game.pt(bears), Some(crate::pt!(8, 8)));
    game.play([p1.cast_in_form(
        dragonfire,
        terms::CastForm::Alternative(terms::KeywordId("702.180a/harmonize"), 0),
    )])?;
    game.play([TestPlayerActions::of(p1).targeting(p2)])?;
    game.play([p1.tap([bears])])?;
    assert_eq!(
        game.last_rejection(),
        None,
        "paying the harmonize cost reduced by the grown creature's current power"
    );
    assert_eq!(
        game.mana_pool(p1),
        mana![],
        "{{5}}{{R}}{{R}} reduced by {{8}} floors at {{0}} generic, leaving {{R}}{{R}}"
    );
    assert!(game.is_tapped(bears));
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert_eq!(game.life(p2), 18);
    assert!(game.moved(dragonfire).to(EXILE).of(p1));
    Ok(())
}

#[test]
fn a_creature_tapped_for_harmonize_gives_no_mana_for_the_same_spell() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([LLANOWAR_ELVES, FOREST])
            .graveyard([CHANNELED_DRAGONFIRE])
            .mana_pool(mana![3, R, R]),
        P2,
    ]);
    let [dragonfire] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(CHANNELED_DRAGONFIRE)?;
    let [elves] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LLANOWAR_ELVES)?;
    game.play([p1.cast_in_form(
        dragonfire,
        terms::CastForm::Alternative(terms::KeywordId("702.180a/harmonize"), 0),
    )])?;
    game.play([TestPlayerActions::of(p1).targeting(p2)])?;
    game.play([p1.tap([elves])])?;
    assert_eq!(
        game.last_rejection(),
        None,
        "702.180a: the Elves are chosen"
    );
    assert!(
        game.is_tapped(elves),
        "702.180a: the creature is tapped when picked for the cost, before the 601.2g mana window"
    );
    game.act(
        p1,
        actions::Action::ActivateManaAbility {
            source: elves.into(),
            produces: cards::ManaType::from(cards::Color::Green),
        },
    )?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotActivateManaAbility {
            permanent: elves.into()
        }),
        "601.2g: a creature tapped for harmonize gives no mana for this spell"
    );
    assert_eq!(game.mana_pool(p1), mana![3, R, R]);
    let err = game.play([p1.pass_priority()]).unwrap_err();
    let [back] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(CHANNELED_DRAGONFIRE)?;
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotPay { spell: back.into() }),
        "732.1: passing abandons the cast"
    );
    assert!(
        !game.is_tapped(elves),
        "732.1: the creature tapped for the cost is untapped again when the cast is returned"
    );
    assert_eq!(game.mana_pool(p1), mana![3, R, R]);
    Ok(())
}

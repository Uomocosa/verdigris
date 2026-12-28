use crate::HAND;
use crate::actions;
use crate::cards;
use crate::cost;
use crate::mana;
use crate::stack;
use crate::testing::*;
use crate::{BATTLEFIELD, GRAVEYARD};
use vocabulary::terms;

#[test]
fn casting_ravens_crime_with_retrace_discards_a_land_makes_the_target_discard_and_returns_to_graveyard()
-> TestResult {
    const MONASTERY_SWIFTSPEAR: Card =
        Card::from_reference(vocabulary::testing::MONASTERY_SWIFTSPEAR);
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([SWAMP, MONASTERY_SWIFTSPEAR]).hand([FOREST]).graveyard([RAVENS_CRIME]),
        P2.hand([GRIZZLY_BEARS]),
    ]);
    let [swamp] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SWAMP)?;
    let [ravens_crime] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(RAVENS_CRIME)?;
    let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
    game.play([p1.activate_ability(swamp.ability())])?;
    game.play([p1.cast(ravens_crime).accept()])?;
    game.play([TestPlayerActions::of(p1).targeting(p2)])?;
    assert_eq!(
        game.trigger_sources().len(),
        0,
        "601.2i: not cast yet, the retrace discard is still to pay"
    );
    game.play([p1.discard([forest])])?;
    assert_eq!(
        game.trigger_sources().len(),
        1,
        "601.2i: cast once all costs are paid, prowesses trigger once"
    );
    assert_eq!(game.mana_pool(p1), mana![]);
    assert!(game.moved(forest).to(GRAVEYARD).of(p1));
    let [on_stack] = game.stack().exactly::<1>(RAVENS_CRIME)?;
    assert!(
        game.app.world().get::<stack::CastWithAlternativeCost>(*on_stack).is_none(),
        "702.81a: retrace is an additional cost, not an alternative cost"
    );
    let additional = game
        .app
        .world()
        .get::<stack::CastWithAdditionalCosts>(*on_stack)
        .cloned()
        .expect("retrace cast should be marked with its additional cost");
    assert!(
        additional.paid.contains(&(terms::KeywordId("702.81a/retrace"), 0)),
        "702.81a: the retrace additional cost was paid"
    );
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.expect([
        P1.battlefield([SWAMP, MONASTERY_SWIFTSPEAR])
            .graveyard([FOREST, RAVENS_CRIME])
            .empty_exile(),
        P2.empty_hand().graveyard([GRIZZLY_BEARS]),
    ])?;
    Ok(())
}

#[test]
fn declining_retrace_on_a_graveyard_cast_returns_the_ravens_crime_to_the_graveyard() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.hand([FOREST]).graveyard([RAVENS_CRIME]).mana_pool(mana![B]),
        P2,
    ]);
    let [ravens_crime] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(RAVENS_CRIME)?;
    let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
    let err = game.play([p1.cast(ravens_crime).decline()]).unwrap_err();
    let [ravens_crime_back] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(RAVENS_CRIME)?;
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotCast {
            spell: ravens_crime_back.into()
        }),
        "601.3: declining the retrace additional cost leaves no permission to cast from the graveyard"
    );
    assert!(game.card(forest).is_in(HAND).of(p1));
    assert_eq!(game.mana_pool(p1), mana![B]);
    Ok(())
}

const RETRACE_TWICE: Card = Card {
    name: TestCardName("Retrace Twice"),
    definition: || {
        cards::sorcery("Retrace Twice", cost![G])
            .keyword(vocabulary::keywords::retrace())
            .keyword(vocabulary::keywords::retrace())
            .spell(vocabulary::card_text::gain_life(3))
    },
};
#[test]
#[ignore = "known bug: with two instances of retrace, accepting the first and declining the second returns the cast with CannotCast, because additional_decline_returns_cast only looks at the instance just declined; expected: 601.3 \"A player can begin to cast a spell only if a rule or effect allows that player to cast it\" with 702.81a \"You may cast this card from your graveyard by discarding a land card\"; fix: return the cast only if no cost tied to that zone was paid and none is still to be asked"]
fn two_retraces_accepting_the_first_and_declining_the_second_still_casts() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.hand([FOREST]).graveyard([RETRACE_TWICE]).mana_pool(mana![G]),
        P2,
    ]);
    let [retrace_twice] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(RETRACE_TWICE)?;
    let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
    game.play([p1.cast(retrace_twice).accept()])?;
    game.play([p1.decline()])?;
    game.play([p1.discard([forest])])?;
    for _ in 0..12 {
        game.tick();
    }
    assert!(
        game.stack().has(RETRACE_TWICE),
        "601.3: one retrace paid is permission enough"
    );
    Ok(())
}

#[test]
fn casting_ravens_crime_with_retrace_and_no_land_to_discard_returns_it_to_the_graveyard()
-> TestResult {
    let (mut game, [p1, ..]) = MockGame::new([
        P1.hand([GRIZZLY_BEARS]).graveyard([RAVENS_CRIME]).mana_pool(mana![B]),
        P2,
    ]);
    let [ravens_crime] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(RAVENS_CRIME)?;
    let err = game.play([p1.cast(ravens_crime).accept()]).unwrap_err();
    let [ravens_crime_back] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(RAVENS_CRIME)?;
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotPay {
            spell: ravens_crime_back.into()
        })
    );
    assert!(game.moved(ravens_crime).to(GRAVEYARD).of(p1));
    assert!(game.card(ravens_crime_back).is_in(GRAVEYARD).of(p1));
    assert_eq!(game.mana_pool(p1), mana![B]);
    game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
    game.player(p1).cards_in(GRAVEYARD).exactly::<0>(GRIZZLY_BEARS)?;
    assert!(game.pending_choice().is_none());
    Ok(())
}

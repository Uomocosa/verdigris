use crate::HAND;
use crate::actions;
use crate::cards;
use crate::cost;
use crate::mana;
use crate::pt;
use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, GRAVEYARD};
use magic_vocabulary::card;

#[test]
fn casting_patron_of_the_moon_with_offering_during_combat_sacrificing_a_moonfolk_reduces_its_cost()
-> TestResult {
    let (mut game, [p1, _p2]) =
        MockGame::builder().turn(1, turns::Step::DeclareAttackers).players([
            P1.battlefield([NETWORK_DISRUPTOR]).hand([PATRON_OF_THE_MOON]).mana_pool(mana![5, U]),
            P2,
        ]);
    let [patron] = game.player(p1).cards_in(HAND).exactly::<1>(PATRON_OF_THE_MOON)?;
    let [disruptor] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(NETWORK_DISRUPTOR)?;
    game.play([p1.cast(patron).accept()])?;
    game.play([p1.sacrifice([disruptor])])?;
    assert_eq!(
        game.last_rejection(),
        None,
        "702.48a: offering lets the patron cast at instant speed, paying the difference"
    );
    assert_eq!(
        game.mana_pool(p1),
        mana![],
        "{{5}}{{U}}{{U}} reduced by the sacrificed disruptor's {{U}}"
    );
    assert!(game.moved(disruptor).to(GRAVEYARD).of(p1));
    assert!(game.stack().has(PATRON_OF_THE_MOON));
    Ok(())
}

const TEST_OFFERING_TWICE: Card = Card {
    name: TestCardName("Test Offering Twice"),
    definition: || {
        card! {
            cards::creature("Test Offering Twice", cost![5, U, U], pt!(5, 4));
            magic_vocabulary::keywords::offering(magic_vocabulary::card_text::filters::subtype(
                magic_vocabulary::MOONFOLK,
            )),
            magic_vocabulary::keywords::offering(magic_vocabulary::card_text::filters::subtype(
                magic_vocabulary::MOONFOLK,
            )),
        }
    },
};

#[test]
fn declining_the_first_offering_and_paying_the_second_reduces_by_the_sacrificed_permanent()
-> TestResult {
    let (mut game, [p1, _p2]) =
        MockGame::builder().turn(1, turns::Step::DeclareAttackers).players([
            P1.battlefield([NETWORK_DISRUPTOR]).hand([TEST_OFFERING_TWICE]).mana_pool(mana![5, U]),
            P2,
        ]);
    let [spell] = game.player(p1).cards_in(HAND).exactly::<1>(TEST_OFFERING_TWICE)?;
    let [disruptor] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(NETWORK_DISRUPTOR)?;
    game.play([p1.cast(spell).decline()])?;
    game.play([p1.accept()])?;
    game.play([p1.sacrifice([disruptor])])?;
    assert_eq!(
        game.last_rejection(),
        None,
        "702.48a: paying the second offering instance allows the instant-speed cast"
    );
    assert_eq!(
        game.mana_pool(p1),
        mana![],
        "{{5}}{{U}}{{U}} reduced by the sacrificed disruptor's {{U}} (second offering instance)"
    );
    assert!(game.moved(disruptor).to(GRAVEYARD).of(p1));
    assert!(game.stack().has(TEST_OFFERING_TWICE));
    Ok(())
}

#[test]
fn declining_offering_at_instant_speed_returns_the_patron_to_hand() -> TestResult {
    let (mut game, [p1, _p2]) =
        MockGame::builder().turn(1, turns::Step::DeclareAttackers).players([
            P1.battlefield([NETWORK_DISRUPTOR])
                .hand([PATRON_OF_THE_MOON])
                .mana_pool(mana![5, U, U]),
            P2,
        ]);
    let [patron] = game.player(p1).cards_in(HAND).exactly::<1>(PATRON_OF_THE_MOON)?;
    let [disruptor] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(NETWORK_DISRUPTOR)?;
    let err = game.play([p1.cast(patron).decline()]).unwrap_err();
    let [patron_back] = game.player(p1).cards_in(HAND).exactly::<1>(PATRON_OF_THE_MOON)?;
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotCast {
            spell: patron_back.into()
        }),
        "702.48a: the instant-speed permission applies only if the offering cost is paid"
    );
    assert!(game.card(disruptor).is_in(BATTLEFIELD).of(p1));
    assert_eq!(game.mana_pool(p1), mana![5, U, U]);
    assert!(!game.card(patron_back).is_on_the_stack());
    Ok(())
}

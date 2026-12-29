use crate::BATTLEFIELD;
use crate::HAND;
use crate::actions;
use crate::cards;
use crate::cost;
use crate::mana;
use crate::pt;
use crate::testing::*;
use vocabulary::card;
use vocabulary::prelude::{pay, when};
use vocabulary::{ENTER, THIS, YOU};

const TEST_TWO_HYBRID_PAYMENT: Card = Card {
    name: TestCardName("Test Two Hybrid Payment"),
    definition: || {
        card! {
            cards::creature("Test Two Hybrid Payment", cost![2, G], pt!(2, 2));
            when(THIS.provided(ENTER), |_| {
                YOU.may(pay(cost![W / B, W / B])).then(|_| YOU.gain_life(3))
            }),
        }
    },
};

#[test]
fn extort_paid_with_white_gains_only_the_life_actually_lost() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([BASILICA_SCREECHER, TUNDRA]).hand([GRIZZLY_BEARS]).mana_pool(mana![1, G]),
        P2.battlefield([TEST_CANT_LOSE_LIFE]),
    ]);
    let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
    let [tundra] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TUNDRA)?;
    game.play([p1.cast(bears), p1.pass_priority(), p2.pass_priority()])?;
    assert!(
        game.pending_choice().is_some(),
        "702.101a: you may pay the hybrid is asked as the extort trigger resolves"
    );
    game.play([p1.accept()])?;
    game.play([
        p1.activate_ability(tundra.mana_ability(cards::ManaType::from(cards::Color::White)))
    ])?;
    assert!(
        game.is_tapped(tundra),
        "605.3a: the held resolution payment lets the payer tap a land for the white mana"
    );
    game.tick();
    game.tick();
    game.tick();
    assert_eq!(
        game.life(p1),
        20,
        "702.101a: you gain life equal to the total life lost this way; P2 lost none"
    );
    assert_eq!(game.life(p2), 20, "119.8: P2 can't lose life");
    assert_eq!(
        game.mana_pool(p1),
        mana![],
        "107.4e: the the hybrid was paid with white"
    );
    Ok(())
}
#[test]
fn extort_paid_with_black_makes_each_opponent_lose_and_you_gain() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([BASILICA_SCREECHER]).hand([GRIZZLY_BEARS]).mana_pool(mana![1, G, B]),
        P2,
    ]);
    let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(bears), p1.pass_priority(), p2.pass_priority()])?;
    game.tick();
    game.tick();
    assert!(
        game.pending_choice().is_some(),
        "702.101a/107.4e: you may pay the hybrid is asked (with black) as the trigger resolves"
    );
    game.play([p1.accept()])?;
    game.tick();
    game.tick();
    game.tick();
    assert_eq!(game.life(p1), 21, "702.101a: you gain the life lost");
    assert_eq!(game.life(p2), 19, "702.101a: each opponent loses 1 life");
    assert_eq!(
        game.mana_pool(p1),
        mana![],
        "107.4e: the the hybrid was paid with black"
    );
    Ok(())
}
#[test]
fn extort_paid_with_black_leaves_white_in_the_pool() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([BASILICA_SCREECHER]).hand([GRIZZLY_BEARS]).mana_pool(mana![1, G, W, B]),
        P2,
    ]);
    let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(bears), p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.accept()])?;
    game.tick();
    game.tick();
    assert!(
        game.pending_choice().is_some(),
        "107.4e: both colours are in the pool, so the payer chooses which colour pays {{W/B}}"
    );
    game.play([TestPlayerActions::of(p1).choose_modes(&[1])])?;
    game.tick();
    game.tick();
    game.tick();
    assert_eq!(
        game.life(p1),
        21,
        "702.101a: you gain life equal to the total life lost"
    );
    assert_eq!(game.life(p2), 19, "702.101a: each opponent loses 1 life");
    assert_eq!(
        game.mana_pool(p1),
        mana![W],
        "107.4e: {{W/B}} paid with black, so the white mana remains"
    );
    Ok(())
}
#[test]
fn extort_gain_is_doubled_by_rhox_faithmender() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([BASILICA_SCREECHER, RHOX_FAITHMENDER])
            .hand([GRIZZLY_BEARS])
            .mana_pool(mana![1, G, W]),
        P2,
    ]);
    let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(bears), p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.accept()])?;
    game.tick();
    game.tick();
    game.tick();
    assert_eq!(
        game.life(p1),
        22,
        "614.1a: Rhox Faithmender doubles the extort gain of the 1 life lost"
    );
    assert_eq!(game.life(p2), 19, "702.101a: each opponent loses 1 life");
    Ok(())
}
#[test]
fn declining_extort_changes_no_life_and_pays_nothing() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([BASILICA_SCREECHER]).hand([GRIZZLY_BEARS]).mana_pool(mana![1, G, W]),
        P2,
    ]);
    let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(bears), p1.pass_priority(), p2.pass_priority()])?;
    assert!(
        game.pending_choice().is_some(),
        "702.101a: the may is asked"
    );
    game.play([p1.decline()])?;
    game.tick();
    game.tick();
    game.tick();
    assert_eq!(game.life(p1), 20, "702.101a: declined, you gain nothing");
    assert_eq!(
        game.life(p2),
        20,
        "702.101a: declined, each opponent loses nothing"
    );
    assert_eq!(
        game.mana_pool(p1),
        mana![W],
        "702.101a: declined, nothing was paid"
    );
    Ok(())
}
#[test]
fn extort_in_three_player_game_drains_each_opponent_and_gains_two() -> TestResult {
    let (mut game, [p1, p2, p3]) = MockGame::new([
        P1.battlefield([BASILICA_SCREECHER]).hand([GRIZZLY_BEARS]).mana_pool(mana![1, G, W]),
        P2,
        P3,
    ]);
    let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([
        p1.cast(bears),
        p1.pass_priority(),
        p2.pass_priority(),
        p3.pass_priority(),
    ])?;
    assert!(
        game.pending_choice().is_some(),
        "702.101a: the may is asked"
    );
    game.play([p1.accept()])?;
    game.tick();
    game.tick();
    game.tick();
    assert_eq!(game.life(p1), 22, "702.101a: you gain the total life lost");
    assert_eq!(game.life(p2), 19, "702.101a: each opponent loses 1 life");
    assert_eq!(game.life(p3), 19, "702.101a: each opponent loses 1 life");
    Ok(())
}
#[test]
fn two_extort_instances_each_trigger_and_each_may_pay() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([BASILICA_SCREECHER, BASILICA_SCREECHER])
            .hand([GRIZZLY_BEARS])
            .mana_pool(mana![1, G, W, W]),
        P2,
    ]);
    let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(bears)])?;
    game.tick();
    game.tick();
    game.tick();
    let pending = game.app.world().resource::<actions::PendingChoice>().as_ref().cloned();
    let Some(actions::Choice::Pick(choice)) = pending else {
        panic!("expected P1 to be asked to order their triggers");
    };
    assert_eq!(choice.id, crate::ORDER_TRIGGERS);
    let instances: Vec<bevy::prelude::Entity> = choice.fixed().unwrap().iter().copied().collect();
    assert_eq!(instances.len(), 2, "702.101b: each instance triggered");
    game.play([p1.order_triggers([instances[0], instances[1]])])?;
    assert_eq!(game.trigger_sources().len(), 2);
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(
        game.pending_choice().is_some(),
        "702.101a: the first may is asked"
    );
    game.play([p1.accept()])?;
    game.tick();
    game.tick();
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(
        game.pending_choice().is_some(),
        "702.101b: each extort instance triggers separately, so a second may is asked"
    );
    game.play([p1.accept()])?;
    game.tick();
    game.tick();
    game.tick();
    assert_eq!(game.life(p1), 22, "702.101a: each paid extort gains 1");
    assert_eq!(game.life(p2), 18, "702.101a: each paid extort drains 1");
    assert_eq!(
        game.mana_pool(p1),
        mana![],
        "702.101a: the hybrid paid twice"
    );
    Ok(())
}

#[test]
#[ignore = "known bug: {W/B}{W/B} during a resolution with W and B in the pool recolours both symbols with one answer, so the cost becomes unpayable and counts as declined; expected: 107.4e, each hybrid symbol represents a cost that can be paid in one of two ways, so the payer chooses per symbol and may pay one with white and the other with black; fix: in wait_for_payment (r608_2_r608_2c_resolve), ask per symbol and only when both answers leave the cost payable"]
fn two_hybrid_symbols_are_paid_with_one_of_each_colour() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([TEST_TWO_HYBRID_PAYMENT]).mana_pool(mana![2, G, W, B]),
        P2,
    ]);
    let [probe] = game.player(p1).cards_in(HAND).exactly::<1>(TEST_TWO_HYBRID_PAYMENT)?;
    game.play([p1.cast(probe), p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(
        game.pending_choice().is_some(),
        "118.12: you may pay {{W/B}}{{W/B}} is asked as the ability resolves"
    );
    game.play([p1.accept()])?;
    for answer in [0, 1] {
        for _ in 0..10 {
            if matches!(game.pending_choice(), Some(actions::Choice::Modes(_))) {
                break;
            }
            game.tick();
        }
        if matches!(game.pending_choice(), Some(actions::Choice::Modes(_))) {
            game.play([TestPlayerActions::of(p1).choose_modes(&[answer])])?;
        }
    }
    for _ in 0..10 {
        game.tick();
    }
    assert_eq!(
        game.life(p1),
        23,
        "107.4e: {{W/B}}{{W/B}} paid with one white and one black, so the gain happens"
    );
    assert_eq!(game.mana_pool(p1), mana![], "107.4e: both mana were spent");
    Ok(())
}

use crate::GRAVEYARD_ORDER;
use crate::actions;
use crate::mana;
use crate::rules;
use crate::testing::*;
use crate::turns;
use crate::{GRAVEYARD, HAND, LIBRARY};

#[test]
fn dredge_replaces_the_draw_with_mill_and_return() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::Upkeep).players([
        P1.graveyard([STINKWEED_IMP]).library([GRIZZLY_BEARS; 7]),
        P2,
    ]);
    let [imp] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(STINKWEED_IMP)?;
    game.play([p1.pass_priority(), p2.pass_priority(), p1.pass_priority()])?;
    game.play([p1.choose_replacement(0)])?;
    game.tick();
    assert!(game.moved(imp).to(HAND).of(p1));
    assert_eq!(game.player(p1).cards_in(LIBRARY).count(), 2);
    Ok(())
}

#[test]
fn declining_dredge_draws_the_card() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::Upkeep).players([
        P1.graveyard([STINKWEED_IMP]).library([
            GRIZZLY_BEARS,
            LIGHTNING_BOLT,
            MURDER,
            FOREST,
            ISLAND,
            SWAMP,
            MOUNTAIN,
        ]),
        P2,
    ]);
    let [imp] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(STINKWEED_IMP)?;
    let [top] = game.player(p1).cards_in(LIBRARY).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.pass_priority(), p2.pass_priority(), p1.pass_priority()])?;
    game.play([p1.choose_replacement(1)])?;
    game.tick();
    assert!(game.moved(top).to(HAND).of(p1));
    assert!(game.card(imp).is_in(GRAVEYARD).of(p1));
    assert_eq!(game.player(p1).cards_in(LIBRARY).count(), 6);
    Ok(())
}

#[test]
fn dredge_is_not_offered_with_fewer_cards_than_the_dredge_number() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::Upkeep).players([
        P1.graveyard([STINKWEED_IMP]).library([GRIZZLY_BEARS; 4]),
        P2,
    ]);
    let [imp] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(STINKWEED_IMP)?;
    let hand_before = game.player(p1).cards_in(HAND).count();
    game.play([
        p1.pass_priority(),
        p2.pass_priority(),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;
    game.tick();
    assert_eq!(game.player(p1).cards_in(HAND).count(), hand_before + 1);
    assert!(game.card(imp).is_in(GRAVEYARD).of(p1));
    assert_eq!(game.player(p1).cards_in(LIBRARY).count(), 3);
    Ok(())
}

#[test]
fn two_dredge_cards_offer_a_choice_of_one_or_none() -> TestResult {
    let (mut game, [p1, _]) = MockGame::builder().turn(2, turns::Step::Upkeep).players([
        P1.graveyard([STINKWEED_IMP, STINKWEED_IMP]).library([GRIZZLY_BEARS; 7]),
        P2,
    ]);
    game.play([p1.pass_priority()])?;
    let mut declined = 0;
    let mut idle_ticks = 0;
    while declined < 2 && idle_ticks < 100 {
        match game.app.world().resource::<actions::PendingChoice>().as_ref().cloned() {
            Some(actions::Choice::Replacement(choice)) => {
                let index = choice
                    .options
                    .iter()
                    .position(|option| matches!(option, rules::ReplacementOutcome::Declined))
                    .expect("one option declines this dredge");
                game.play([p1.choose_replacement(index)])?;
                declined += 1;
                idle_ticks = 0;
            }
            Some(actions::Choice::Pick(pick)) if pick.id == GRAVEYARD_ORDER => {
                let cards: Vec<_> =
                    pick.fixed().expect("fixed graveyard order").iter().copied().collect();
                game.act(p1, actions::Action::Choose(cards))?;
                idle_ticks = 0;
            }
            _ => {
                idle_ticks += 1;
                if game.priority().holder.is_some() {
                    game.pass_priority()?;
                } else {
                    game.tick();
                }
            }
        }
    }
    assert_eq!(declined, 2, "both dredge offers were declined");
    game.tick();
    assert_eq!(game.player(p1).cards_in(GRAVEYARD).count(), 2);
    assert_eq!(game.player(p1).cards_in(HAND).count(), 1);
    assert_eq!(game.player(p1).cards_in(LIBRARY).count(), 6);
    Ok(())
}

#[test]
fn each_draw_of_divination_can_dredge_including_a_card_milled_by_the_first() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([DIVINATION])
            .graveyard([STINKWEED_IMP])
            .library([
                GRIZZLY_BEARS,
                LIGHTNING_BOLT,
                MURDER,
                FOREST,
                STINKWEED_IMP,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
            ])
            .mana_pool(mana![2, U]),
        P2,
    ]);
    let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION)?;
    game.play([p1.cast(divination).pass_priority(), p2.pass_priority()])?;
    let mut accepted = 0;
    let mut idle_ticks = 0;
    while accepted < 2 && idle_ticks < 100 {
        match game.app.world().resource::<actions::PendingChoice>().as_ref().cloned() {
            Some(actions::Choice::Replacement(_)) => {
                game.play([p1.choose_replacement(0)])?;
                accepted += 1;
                idle_ticks = 0;
            }
            Some(actions::Choice::Pick(pick)) if pick.id == GRAVEYARD_ORDER => {
                let cards: Vec<_> =
                    pick.fixed().expect("fixed graveyard order").iter().copied().collect();
                game.act(p1, actions::Action::Choose(cards))?;
                idle_ticks = 0;
            }
            _ => {
                idle_ticks += 1;
                game.tick();
            }
        }
    }
    assert_eq!(accepted, 2, "both draws were dredged");
    game.pass_priority_all()?;
    game.pass_priority_all()?;
    game.tick();
    assert_eq!(
        game.player(p1).cards_in(HAND).exactly::<2>(STINKWEED_IMP)?.len(),
        2
    );
    assert_eq!(game.player(p1).cards_in(LIBRARY).count(), 1);
    assert_eq!(game.player(p1).cards_in(GRAVEYARD).count(), 10);
    Ok(())
}

#[test]
fn second_dredge_survives_a_slow_graveyard_order_answer() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([DIVINATION])
            .graveyard([STINKWEED_IMP])
            .library([
                GRIZZLY_BEARS,
                LIGHTNING_BOLT,
                MURDER,
                FOREST,
                STINKWEED_IMP,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
            ])
            .mana_pool(mana![2, U]),
        P2,
    ]);
    let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION)?;
    game.play([p1.cast(divination).pass_priority(), p2.pass_priority()])?;
    game.play([p1.choose_replacement(0)])?;
    for _ in 0..10 {
        game.tick();
    }
    let pending = game.app.world().resource::<actions::PendingChoice>().as_ref().cloned();
    let Some(actions::Choice::Pick(pick)) = pending else {
        panic!("the graveyard-order pick is still open after ten idle frames");
    };
    assert_eq!(pick.id, GRAVEYARD_ORDER);
    let cards: Vec<_> = pick.fixed().expect("fixed graveyard order").iter().copied().collect();
    game.act(p1, actions::Action::Choose(cards))?;
    game.play([p1.choose_replacement(0)])?;
    game.pass_priority_all()?;
    game.pass_priority_all()?;
    game.tick();
    assert_eq!(
        game.player(p1).cards_in(HAND).exactly::<2>(STINKWEED_IMP)?.len(),
        2
    );
    Ok(())
}

#[test]
fn opponent_dredges_on_their_own_draw_step() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::Upkeep).players([
        P1,
        P2.active().graveyard([STINKWEED_IMP]).library([GRIZZLY_BEARS; 7]),
    ]);
    let [imp] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(STINKWEED_IMP)?;
    game.play([p2.pass_priority(), p1.pass_priority(), p2.pass_priority()])?;
    game.play([p2.choose_replacement(0)])?;
    game.tick();
    assert!(game.moved(imp).to(HAND).of(p2));
    assert_eq!(game.player(p2).cards_in(LIBRARY).count(), 2);
    Ok(())
}

#[test]
fn a_dredged_draw_does_not_trigger_jaces_erasure() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::Upkeep).players([
        P1.battlefield([JACES_ERASURE]).graveyard([STINKWEED_IMP]).library([GRIZZLY_BEARS; 7]),
        P2,
    ]);
    let [imp] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(STINKWEED_IMP)?;
    game.play([p1.pass_priority(), p2.pass_priority(), p1.pass_priority()])?;
    game.play([p1.choose_replacement(0)])?;
    game.tick();
    if let Some(actions::Choice::Pick(pick)) = game.pending_choice()
        && pick.id == GRAVEYARD_ORDER
    {
        let cards: Vec<_> = pick.fixed().expect("fixed graveyard order").iter().copied().collect();
        game.act(p1, actions::Action::Choose(cards))?;
    }
    game.tick();
    assert!(game.moved(imp).to(HAND).of(p1));
    assert_eq!(game.stack().count(), 0);
    assert!(game.pending_choice().is_none());
    assert_eq!(game.player(p1).cards_in(LIBRARY).count(), 2);
    assert_eq!(game.player(p2).cards_in(LIBRARY).count(), 12);
    assert_eq!(game.player(p2).cards_in(GRAVEYARD).count(), 0);
    Ok(())
}

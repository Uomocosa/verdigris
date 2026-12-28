use crate::BATTLEFIELD;
use crate::HAND;
use crate::cards;
use crate::cost;
use crate::mana;
use crate::prelude::*;
use crate::stack;
use crate::testing::*;
use crate::turns;
use vocabulary::card_text::put;

#[test]
fn a_dashed_creature_attacks_at_once_and_returns_to_hand_at_the_next_end_step() -> TestResult {
    let (mut game, [p1, p2]) =
        MockGame::new([P1.hand([KOLAGHAN_SKIRMISHER]).mana_pool(mana![2, B]), P2]);
    let [skirmisher] = game.player(p1).cards_in(HAND).exactly::<1>(KOLAGHAN_SKIRMISHER)?;
    game.play([p1.cast(skirmisher).accept()])?;
    game.tick();
    game.tick();
    assert_eq!(game.last_rejection(), None, "accepting dash");
    assert_eq!(game.mana_pool(p1), mana![]);
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    let [skirmisher] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(KOLAGHAN_SKIRMISHER)?;
    assert_eq!(
        game.stack().count(),
        0,
        "702.109a: no ability is on the stack as the dashed permanent enters; the delayed trigger is already created"
    );
    assert_eq!(
        game.with_query::<&stack::DelayedTrigger, _>(|found| found.iter().count()),
        1,
        "702.109a: the delayed return trigger was created as the spell resolved"
    );
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([skirmisher]),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;
    assert_eq!(game.life(p2), 18);

    game.play([p1.pass_to(turns::Step::End), p2.pass_to(turns::Step::End)])?;
    game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(KOLAGHAN_SKIRMISHER)?;
    game.pass_priority()?;
    assert!(game.trigger_sources().contains(&skirmisher.into()));
    game.pass_priority()?;
    game.pass_priority()?;
    game.pass_priority()?;
    game.pass_priority()?;
    assert!(game.moved(skirmisher).to(HAND).of(p1));
    game.player(p1).cards_in(HAND).exactly::<1>(KOLAGHAN_SKIRMISHER)?;
    Ok(())
}

#[test]
fn a_dashed_creature_enters_tapped_without_a_replacement_choice_against_imposing_sovereign()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([KOLAGHAN_SKIRMISHER]).mana_pool(mana![2, B]),
        P2.battlefield([IMPOSING_SOVEREIGN]),
    ]);
    let [skirmisher] = game.player(p1).cards_in(HAND).exactly::<1>(KOLAGHAN_SKIRMISHER)?;
    game.play([p1.cast(skirmisher).accept()])?;
    game.tick();
    game.tick();
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.tick();
    game.tick();
    assert_eq!(
        game.pending_choice(),
        None,
        "702.109a: dash creates its delayed trigger without changing how the permanent enters, so 616.1 asks nothing about ordering it against Imposing Sovereign"
    );
    let [skirmisher] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(KOLAGHAN_SKIRMISHER)?;
    assert!(
        game.is_tapped(skirmisher),
        "Imposing Sovereign: creatures your opponents control enter tapped"
    );
    assert_eq!(
        game.with_query::<&stack::DelayedTrigger, _>(|found| found.iter().count()),
        1,
        "702.109a: the delayed return trigger was still created"
    );
    Ok(())
}

const BLINKER: Card = Card {
    name: TestCardName("Test Blinker"),
    definition: || {
        {
            cards::instant("Test Blinker", cost![W]).spell(
                exile(vocabulary::card_text::target(
                    1,
                    vocabulary::card_text::creature(),
                ))
                .then(|gone| {
                    put(gone).into(BATTLEFIELD.under(vocabulary::terms::arg_ref::OWNER)).into()
                }),
            )
        }
    },
};

#[test]
#[ignore = "known bug: a dashed creature exiled and returned is still put into its owner's hand at the end step; expected: 603.7c 'if that object left that zone and then returned, it's a new object and thus won't be affected'; fix: check `from` on the object the ability names before following the zone chain (mtds/effect_performer/move_to_zone.rs)"]
fn a_dashed_creature_exiled_and_returned_stays_on_the_battlefield_at_the_next_end_step()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([KOLAGHAN_SKIRMISHER, BLINKER]).mana_pool(mana![2, B, W]),
        P2,
    ]);
    let [skirmisher] = game.player(p1).cards_in(HAND).exactly::<1>(KOLAGHAN_SKIRMISHER)?;
    let [blinker] = game.player(p1).cards_in(HAND).exactly::<1>(BLINKER)?;
    game.play([p1.cast(skirmisher).accept()])?;
    game.tick();
    game.tick();
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    while game.stack().count() > 0 {
        game.pass_priority()?;
    }
    game.tick();
    assert_eq!(
        game.with_query::<&stack::DelayedTrigger, _>(|found| found.iter().count()),
        1,
        "702.109a: the delayed return trigger was created as the dashed permanent entered"
    );
    let [skirmisher] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(KOLAGHAN_SKIRMISHER)?;
    game.play([
        p1.cast(blinker).targeting(skirmisher).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.tick();
    game.tick();
    let [returned] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(KOLAGHAN_SKIRMISHER)?;
    assert_ne!(
        returned, skirmisher,
        "400.7: the returned card is a new object"
    );
    game.play([p1.pass_to(turns::Step::End), p2.pass_to(turns::Step::End)])?;
    for _ in 0..4 {
        game.pass_priority()?;
    }
    assert!(
        game.player(p1).cards_in(BATTLEFIELD).has(KOLAGHAN_SKIRMISHER),
        "603.7c: if that object left that zone and then returned, it's a new object and thus won't be affected"
    );
    Ok(())
}

#[test]
fn a_creature_dashed_on_an_opponents_turn_returns_to_hand_at_that_turns_end_step() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
        P1.battlefield([LEYLINE_OF_ANTICIPATION])
            .hand([KOLAGHAN_SKIRMISHER])
            .mana_pool(mana![2, B]),
        P2.active(),
    ]);
    let [skirmisher] = game.player(p1).cards_in(HAND).exactly::<1>(KOLAGHAN_SKIRMISHER)?;
    game.play([p2.pass_priority()])?;
    game.play([p1.cast(skirmisher).accept()])?;
    game.tick();
    game.tick();
    assert_eq!(
        game.last_rejection(),
        None,
        "accepting dash on the opponent's turn"
    );
    assert_eq!(game.mana_pool(p1), mana![]);
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    let [skirmisher] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(KOLAGHAN_SKIRMISHER)?;

    game.play([p2.pass_to(turns::Step::End), p1.pass_to(turns::Step::End)])?;
    game.pass_priority()?;
    assert!(
        game.trigger_sources().contains(&skirmisher.into()),
        "603.7b: the next end step is the end step of the opponent's turn, where it began"
    );
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.pass_priority()?;
    assert!(game.moved(skirmisher).to(HAND).of(p1));
    Ok(())
}

#[test]
fn a_creature_cast_for_its_mana_cost_rather_than_dash_stays_on_the_battlefield() -> TestResult {
    let (mut game, [p1, p2]) =
        MockGame::new([P1.hand([KOLAGHAN_SKIRMISHER]).mana_pool(mana![1, B]), P2]);
    let [skirmisher] = game.player(p1).cards_in(HAND).exactly::<1>(KOLAGHAN_SKIRMISHER)?;
    game.play([p1.cast(skirmisher).decline()])?;
    game.tick();
    game.tick();
    assert_eq!(game.last_rejection(), None, "declining dash");
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(KOLAGHAN_SKIRMISHER)?;
    game.play([
        p1.pass_to(turns::Step::End),
        p2.pass_to(turns::Step::End),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;
    game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(KOLAGHAN_SKIRMISHER)?;
    Ok(())
}

use crate::HAND;
use crate::actions;
use crate::cards;
use crate::events;
use crate::mana;
use crate::rules;
use crate::testing::*;
use crate::turns;

#[test]
fn a_card_without_a_companion_ability_is_not_revealed() {
    let (game, [_p1, _p2]) = MockGame::new([P1.companion(GRIZZLY_BEARS), P2]);
    assert!(
        game.revealed_companion().is_none(),
        "103.2b: only a card with a companion ability may be revealed this way"
    );
}

#[test]
#[ignore = "known bug: the printed companion condition is not evaluated against the starting deck, so a deck that does not fulfil it still reveals the card; expected: 103.2b \"only if their deck fulfills the condition of that card's companion ability\"; fix: evaluate CardDefinition::companion_condition against the setup deck at placement in spawn_companion"]
fn a_companion_whose_condition_the_deck_does_not_fulfil_is_not_revealed() {
    let (game, [_p1, _p2]) = MockGame::new([
        P1.companion(KAHEERA_THE_ORPHANGUARD).library([GRIZZLY_BEARS]),
        P2,
    ]);
    assert!(
        game.revealed_companion().is_none(),
        "103.2b: only if their deck fulfills the condition"
    );
}

#[test]
fn the_companion_action_cannot_be_taken_twice() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.companion(KAHEERA_THE_ORPHANGUARD).mana_pool(mana![6]),
        P2,
    ]);
    let companion =
        TestCard(game.revealed_companion().expect("the revealed companion was spawned"));

    game.play([p1.companion(companion)])?;
    let [in_hand] = game.player(p1).cards_in(HAND).exactly::<1>(KAHEERA_THE_ORPHANGUARD)?;
    game.act(p1, actions::Action::Companion(*in_hand))?;

    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotCompanion { card: *in_hand }),
        "116.2g: only if they haven’t done so yet this game"
    );
    assert!(game.card(in_hand).is_in(HAND).of(p1), "still in hand");
    assert_eq!(game.mana_pool(p1), mana![3], "nothing more was paid");
    Ok(())
}

#[test]
fn the_companion_action_needs_a_main_phase_of_your_turn_with_an_empty_stack() -> TestResult {
    let (mut game, [p1, p2]) =
        MockGame::builder().turn(2, turns::Step::BeginningOfCombat).players([
            P1.companion(KAHEERA_THE_ORPHANGUARD).hand([LIGHTNING_BOLT]).mana_pool(mana![3, R]),
            P2.active(),
        ]);
    let companion =
        TestCard(game.revealed_companion().expect("the revealed companion was spawned"));
    let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;

    game.play([p2.pass_priority()])?;
    game.act(p1, actions::Action::Companion(*companion))?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotCompanion { card: *companion }),
        "116.2g: not during combat, and not on an opponent’s turn"
    );

    game.play([p1.cast(bolt).targeting(p2)])?;
    assert!(game.stack().has(LIGHTNING_BOLT), "the stack is not empty");
    game.act(p1, actions::Action::Companion(*companion))?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotCompanion { card: *companion }),
        "116.2g: the stack is empty"
    );
    assert_eq!(
        game.mana_pool(p1),
        mana![3],
        "nothing was paid for the companion action"
    );
    Ok(())
}

#[test]
fn the_companion_action_without_three_mana_is_refused() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.companion(KAHEERA_THE_ORPHANGUARD).mana_pool(mana![2]),
        P2,
    ]);
    let companion =
        TestCard(game.revealed_companion().expect("the revealed companion was spawned"));

    game.app.update();
    let legal = game.app.world().resource::<actions::LegalActions>().clone();
    assert!(
        legal.actions.contains(&(
            actions::Action::Companion(*companion),
            rules::Legality::Illegal(vec![rules::Why::Restriction(events::companion::CANNOT_PAY)]),
        )),
        "702.139a: pay {{3}} — without it the action is not legal, got {:?}",
        legal.actions
    );
    game.assert_legal_actions_agree()?;

    game.act(p1, actions::Action::Companion(*companion))?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotCompanion { card: *companion }),
        "702.139a: refused without {{3}}"
    );
    assert_eq!(game.mana_pool(p1), mana![2], "nothing was paid");
    Ok(())
}

#[test]
fn paying_three_puts_the_revealed_companion_into_hand() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.companion(KAHEERA_THE_ORPHANGUARD).mana_pool(mana![3]),
        P2,
    ]);
    let companion = game.revealed_companion().expect("the revealed companion was spawned");
    let companion = TestCard(companion);

    game.app.update();
    let legal = game.app.world().resource::<actions::LegalActions>().clone();
    assert!(
        legal.actions.contains(&(
            actions::Action::Companion(*companion),
            rules::Legality::Legal
        )),
        "116.2g: pay {{3}} in own main phase with priority and an empty stack, got {:?}",
        legal.actions
    );
    game.assert_legal_actions_agree()?;

    let rejections_before = game.rejection_count();
    game.play([p1.companion(companion)])?;

    assert!(
        game.player(p1).cards_in(HAND).has(KAHEERA_THE_ORPHANGUARD),
        "702.139a: put that card into your hand"
    );
    assert_eq!(
        game.mana_pool(p1),
        cards::ManaPool::EMPTY,
        "702.139a: pay {{3}}"
    );
    assert_eq!(
        game.stack().count(),
        0,
        "116.2g: a special action doesn’t use the stack"
    );
    assert_eq!(
        game.priority_player(),
        Some(p1.id),
        "116.3: that player receives priority afterward"
    );
    assert_eq!(
        game.rejection_count(),
        rejections_before,
        "116.2g: accepted"
    );
    let _ = p2;
    Ok(())
}

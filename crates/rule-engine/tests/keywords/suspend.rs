use crate::BATTLEFIELD;
use crate::EXILE;
use crate::HAND;
use crate::actions;
use crate::cards;
use crate::counters;
use crate::events;
use crate::mana;
use crate::rules;
use crate::testing::*;
use crate::turns;
use bevy::ecs::system::RunSystemOnce;

#[test]
fn declining_the_suspend_cast_leaves_the_card_exiled_with_no_time_counters() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([P1.hand([ANCESTRAL_VISION]).mana_pool(mana![U]), P2]);
    let [vision] = game.player(p1).cards_in(HAND).exactly::<1>(ANCESTRAL_VISION)?;
    game.play([p1.suspend(vision)])?;
    let [exiled] = game.player(p1).cards_in(EXILE).exactly::<1>(ANCESTRAL_VISION)?;

    for _ in 0..4 {
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p2.end_turn(), p1.end_turn()])?;
        game.play([p1.pass_to(turns::Step::Upkeep)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
    }
    assert_eq!(
        game.get::<counters::Counters>(exiled).map_or(0, |held| held.get(magic_vocabulary::TIME)),
        0
    );
    for _ in 0..40 {
        if game.pending_choice().is_some() {
            break;
        }
        game.pass_priority()?;
    }
    assert!(game.pending_choice().is_some(), "702.62a: the may is asked");
    game.play([p1.decline()])?;
    game.tick();
    game.tick();
    assert!(
        game.card(exiled).is_in(EXILE).of(p1),
        "702.62a: if you don’t, it remains exiled"
    );
    assert_eq!(
        game.get::<counters::Counters>(exiled).map_or(0, |held| held.get(magic_vocabulary::TIME)),
        0
    );
    Ok(())
}

#[test]
fn a_creature_cast_by_suspend_has_haste_until_its_controller_loses_control() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([DURKWOOD_BALOTH]).mana_pool(mana![G]),
        P2.hand([ACT_OF_TREASON]).battlefield([MOUNTAIN, MOUNTAIN, MOUNTAIN]),
    ]);
    let [baloth] = game.player(p1).cards_in(HAND).exactly::<1>(DURKWOOD_BALOTH)?;
    game.play([p1.suspend(baloth)])?;
    let [exiled] = game.player(p1).cards_in(EXILE).exactly::<1>(DURKWOOD_BALOTH)?;
    assert_eq!(
        game.get::<counters::Counters>(exiled).map_or(0, |held| held.get(magic_vocabulary::TIME)),
        5
    );

    for _ in 0..5 {
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p2.end_turn(), p1.end_turn()])?;
        game.play([p1.pass_to(turns::Step::Upkeep)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
    }
    assert_eq!(
        game.get::<counters::Counters>(exiled).map_or(0, |held| held.get(magic_vocabulary::TIME)),
        0
    );
    for _ in 0..40 {
        if game.pending_choice().is_some() {
            break;
        }
        game.pass_priority()?;
    }
    game.play([p1.accept()])?;
    game.tick();
    game.tick();
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    let [on_battlefield] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DURKWOOD_BALOTH)?;
    assert_eq!(game.pt(on_battlefield), Some(crate::pt!(5, 5)));

    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
    ])?;
    game.play([p1.declare_attackers([on_battlefield])])?;
    assert!(
        game.is_attacking(on_battlefield),
        "702.62a: a creature cast this way gains haste"
    );

    let [treason] = game.player(p2).cards_in(HAND).exactly::<1>(ACT_OF_TREASON)?;
    let [mountain1, mountain2, mountain3] =
        game.player(p2).cards_in(BATTLEFIELD).exactly::<3>(MOUNTAIN)?;
    game.play([p1.end_turn()])?;
    for _ in 0..60 {
        let turn = *game.turn();
        if turn.step == turns::Step::PrecombatMain && turn.active == p2.id {
            break;
        }
        game.pass_priority_all()?;
    }
    game.play([p2
        .activate_ability(mountain1.ability())
        .activate_ability(mountain2.ability())
        .activate_ability(mountain3.ability())])?;
    game.play([
        p2.cast(treason).targeting(on_battlefield).pass_priority(),
        p1.pass_priority(),
    ])?;
    game.tick();
    game.tick();
    assert_eq!(
        game.get::<cards::Controller>(on_battlefield).map(|held| **held),
        Some(p2.id.0),
        "702.62a setup: Act of Treason gave p2 control of the baloth"
    );

    game.play([p2.end_turn(), p1.end_turn()])?;
    game.play([p1.pass_to(turns::Step::PrecombatMain)])?;
    assert_eq!(
        game.get::<cards::Controller>(on_battlefield).map(|held| **held),
        Some(p1.id.0),
        "702.62a setup: control returned to p1"
    );
    let baloth = on_battlefield;
    game.app.world_mut().run_system_once(move |answers: rules::Rules| {
        assert!(
            !answers
                .characteristics(*baloth, false)
                .keywords
                .iter()
                .any(|keyword| keyword.id == crate::keywords::HASTE),
            "702.62a: haste from suspend ends when you lose control of the permanent, even after control returns"
        );
    }).unwrap();
    Ok(())
}

#[test]
fn a_card_prohibited_from_beginning_to_cast_cannot_be_suspended() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([RULE_OF_LAW])
            .hand([ANCESTRAL_VISION, GRIZZLY_BEARS])
            .mana_pool(mana![1, G, U]),
        P2,
    ]);
    let [vision] = game.player(p1).cards_in(HAND).exactly::<1>(ANCESTRAL_VISION)?;
    let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(bears).pass_priority(), p2.pass_priority()])?;

    game.act(p1, actions::Action::Suspend(*vision))?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotSuspend { card: *vision }),
        "702.62c: Rule of Law prohibits beginning to cast a second spell this turn"
    );
    assert!(game.card(vision).is_in(HAND).of(p1), "still in hand");
    Ok(())
}

#[test]
fn suspending_without_the_suspend_cost_is_not_listed_as_legal_and_is_refused() -> TestResult {
    let (mut game, [p1, _p2]) =
        MockGame::new([P1.hand([ANCESTRAL_VISION]).mana_pool(mana![R]), P2]);
    let [vision] = game.player(p1).cards_in(HAND).exactly::<1>(ANCESTRAL_VISION)?;

    game.app.update();
    let legal = game.app.world().resource::<actions::LegalActions>().clone();
    assert!(
        legal.actions.contains(&(
            actions::Action::Suspend(*vision),
            rules::Legality::Illegal(vec![rules::Why::Restriction(events::suspend::CANNOT_PAY)]),
        )),
        "702.62a: pay [cost] \u{2014} without it is not listed as legal, got {:?}",
        legal.actions
    );
    game.assert_legal_actions_agree()?;

    game.act(p1, actions::Action::Suspend(*vision))?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotSuspend { card: *vision }),
        "702.62a: refused without the suspend cost"
    );
    assert!(game.card(vision).is_in(HAND).of(p1), "still in hand");
    assert_eq!(game.mana_pool(p1), mana![R], "nothing was paid");
    Ok(())
}

#[test]
fn a_sorcery_speed_card_cannot_be_suspended_during_combat() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::builder()
        .turn(1, turns::Step::DeclareAttackers)
        .players([P1.hand([ANCESTRAL_VISION]).mana_pool(mana![U]), P2]);
    let [vision] = game.player(p1).cards_in(HAND).exactly::<1>(ANCESTRAL_VISION)?;

    game.act(p1, actions::Action::Suspend(*vision))?;

    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotSuspend { card: *vision }),
        "116.2f: only if they could begin to cast that card"
    );
    assert!(game.card(vision).is_in(HAND).of(p1), "still in hand");
    assert_eq!(game.mana_pool(p1), mana![U], "nothing was paid");
    Ok(())
}

#[test]
fn a_sorcery_speed_card_cannot_be_suspended_on_an_opponents_turn() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::builder()
        .turn(2, turns::Step::PrecombatMain)
        .players([P1.hand([ANCESTRAL_VISION]).mana_pool(mana![U]), P2.active()]);
    let [vision] = game.player(p1).cards_in(HAND).exactly::<1>(ANCESTRAL_VISION)?;

    game.play([p2.pass_priority()])?;
    assert_eq!(game.priority_player(), Some(p1.id));
    game.act(p1, actions::Action::Suspend(*vision))?;

    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotSuspend { card: *vision }),
        "116.2f/702.62a: a sorcery could not begin to be cast on an opponent’s turn"
    );
    assert!(game.card(vision).is_in(HAND).of(p1), "still in hand");
    assert_eq!(game.mana_pool(p1), mana![U], "nothing was paid");
    Ok(())
}

#[test]
fn a_sorcery_speed_card_can_be_suspended_on_an_opponents_turn_with_leyline_of_anticipation()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
        P1.battlefield([LEYLINE_OF_ANTICIPATION]).hand([ANCESTRAL_VISION]).mana_pool(mana![U]),
        P2.active(),
    ]);
    let [vision] = game.player(p1).cards_in(HAND).exactly::<1>(ANCESTRAL_VISION)?;

    game.play([p2.pass_priority()])?;
    assert_eq!(game.priority_player(), Some(p1.id));
    let rejections_before = game.rejection_count();
    game.play([p1.suspend(vision)])?;

    let [exiled] = game.player(p1).cards_in(EXILE).exactly::<1>(ANCESTRAL_VISION)?;
    assert_eq!(
        game.get::<counters::Counters>(exiled).map_or(0, |held| held.get(magic_vocabulary::TIME)),
        4,
        "702.62a: exiled with four time counters"
    );
    assert_eq!(
        game.rejection_count(),
        rejections_before,
        "116.2f/702.62a: Leyline of Anticipation lets its controller begin to cast a sorcery on an opponent’s turn, so suspending is allowed"
    );
    Ok(())
}

#[test]
fn a_sorcery_speed_card_cannot_be_suspended_while_the_stack_is_not_empty() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([ANCESTRAL_VISION, LIGHTNING_BOLT]).mana_pool(mana![U, R]),
        P2,
    ]);
    let [vision] = game.player(p1).cards_in(HAND).exactly::<1>(ANCESTRAL_VISION)?;
    let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;

    game.play([p1.cast(bolt).targeting(p2)])?;
    assert!(game.stack().has(LIGHTNING_BOLT), "the stack is not empty");
    game.act(p1, actions::Action::Suspend(*vision))?;

    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotSuspend { card: *vision }),
        "116.2f/702.62a: a sorcery could not begin to be cast while the stack is not empty"
    );
    assert!(game.card(vision).is_in(HAND).of(p1), "still in hand");
    assert_eq!(game.mana_pool(p1), mana![U], "only the bolt was paid for");
    Ok(())
}

#[test]
fn a_card_with_awaken_impending_or_reinforce_cannot_be_suspended() -> TestResult {
    let pool = mana![10, U, U, U, U, U, U, R, R, R, R, W, W, W, W];
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.hand([
            COASTAL_DISCOVERY,
            OVERLORD_OF_THE_BOILERBILGES,
            BURRENTON_BOMBARDIER,
            ANCESTRAL_VISION,
            SAW_IT_COMING,
            DJINN_OF_FOOLS_FALL,
        ])
        .mana_pool(pool),
        P2,
    ]);
    let [discovery] = game.player(p1).cards_in(HAND).exactly::<1>(COASTAL_DISCOVERY)?;
    let [overlord] = game.player(p1).cards_in(HAND).exactly::<1>(OVERLORD_OF_THE_BOILERBILGES)?;
    let [bombardier] = game.player(p1).cards_in(HAND).exactly::<1>(BURRENTON_BOMBARDIER)?;
    let [vision] = game.player(p1).cards_in(HAND).exactly::<1>(ANCESTRAL_VISION)?;
    let [saw] = game.player(p1).cards_in(HAND).exactly::<1>(SAW_IT_COMING)?;
    let [djinn] = game.player(p1).cards_in(HAND).exactly::<1>(DJINN_OF_FOOLS_FALL)?;

    game.app.update();
    let legal = game.app.world().resource::<actions::LegalActions>().clone();
    for card in [discovery, overlord, bombardier] {
        assert!(
            !legal.actions.iter().any(|(action, _)| action == &actions::Action::Suspend(*card)),
            "702.62a: only a card with suspend has this ability, got {:?}",
            legal.actions
        );
    }
    game.assert_legal_actions_agree()?;

    for (action, words) in [
        (
            actions::Action::Plot(*vision),
            "702.170a: suspend is not plot",
        ),
        (
            actions::Action::Foretell(*vision),
            "702.143a: suspend is not foretell",
        ),
        (
            actions::Action::Suspend(*saw),
            "702.62a: foretell is not suspend",
        ),
        (
            actions::Action::Foretell(*djinn),
            "702.143a: plot is not foretell",
        ),
    ] {
        assert!(
            !legal.actions.iter().any(|(listed, _)| listed == &action),
            "{words}, got {:?}",
            legal.actions
        );
    }

    let [discovery] = game.player(p1).cards_in(HAND).exactly::<1>(COASTAL_DISCOVERY)?;
    let [overlord] = game.player(p1).cards_in(HAND).exactly::<1>(OVERLORD_OF_THE_BOILERBILGES)?;
    let [bombardier] = game.player(p1).cards_in(HAND).exactly::<1>(BURRENTON_BOMBARDIER)?;
    let [vision] = game.player(p1).cards_in(HAND).exactly::<1>(ANCESTRAL_VISION)?;
    let [saw] = game.player(p1).cards_in(HAND).exactly::<1>(SAW_IT_COMING)?;
    let [djinn] = game.player(p1).cards_in(HAND).exactly::<1>(DJINN_OF_FOOLS_FALL)?;

    for card in [discovery, overlord, bombardier] {
        game.act(p1, actions::Action::Suspend(*card))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotSuspend { card: *card }),
            "702.62a: awaken, impending and reinforce are not suspend"
        );
        assert!(game.card(card).is_in(HAND).of(p1), "still in hand");
    }
    for (action, card, rejection, words) in [
        (
            actions::Action::Plot(*vision),
            vision,
            actions::Rejected::CannotPlot { card: *vision },
            "702.170a: a card with suspend has no plot ability",
        ),
        (
            actions::Action::Foretell(*vision),
            vision,
            actions::Rejected::CannotForetell { card: *vision },
            "702.143a: a card with suspend has no foretell ability",
        ),
        (
            actions::Action::Suspend(*saw),
            saw,
            actions::Rejected::CannotSuspend { card: *saw },
            "702.62a: a card with foretell has no suspend ability",
        ),
        (
            actions::Action::Foretell(*djinn),
            djinn,
            actions::Rejected::CannotForetell { card: *djinn },
            "702.143a: a card with plot has no foretell ability",
        ),
    ] {
        game.act(p1, action)?;
        assert_eq!(game.last_rejection(), Some(&rejection), "{words}");
        assert!(game.card(card).is_in(HAND).of(p1), "{words}: still in hand");
    }
    assert_eq!(game.mana_pool(p1), pool, "nothing was paid");
    Ok(())
}

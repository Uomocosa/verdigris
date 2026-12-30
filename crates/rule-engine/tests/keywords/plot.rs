use crate::BATTLEFIELD;
use crate::EXILE;
use crate::HAND;
use crate::actions;
use crate::cards;
use crate::events;
use crate::mana;
use crate::rules;
use crate::testing::*;
use crate::turns;

const PLOT_FORM: magic_vocabulary::terms::CastForm = magic_vocabulary::terms::CastForm::Alternative(
    magic_vocabulary::terms::KeywordId("702.170a/plot"),
    0,
);

#[test]
fn plotting_without_the_plot_cost_is_not_listed_as_legal_and_is_refused() -> TestResult {
    let (mut game, [p1, _p2]) =
        MockGame::new([P1.hand([DJINN_OF_FOOLS_FALL]).mana_pool(mana![U]), P2]);
    let [djinn] = game.player(p1).cards_in(HAND).exactly::<1>(DJINN_OF_FOOLS_FALL)?;

    game.app.update();
    let legal = game.app.world().resource::<actions::LegalActions>().clone();
    assert!(
        legal.actions.contains(&(
            actions::Action::Plot(*djinn),
            rules::Legality::Illegal(vec![rules::Why::Restriction(events::plot::CANNOT_PAY)]),
        )),
        "702.170a: pay [cost] \u{2014} without it is not listed as legal, got {:?}",
        legal.actions
    );
    game.assert_legal_actions_agree()?;

    game.act(p1, actions::Action::Plot(*djinn))?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotPlot { card: *djinn }),
        "702.170a: refused without the plot cost"
    );
    assert!(game.card(djinn).is_in(HAND).of(p1), "still in hand");
    assert_eq!(game.mana_pool(p1), mana![U], "nothing was paid");
    Ok(())
}

#[test]
fn plotting_during_combat_is_refused() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::builder()
        .turn(1, turns::Step::DeclareAttackers)
        .players([P1.hand([DJINN_OF_FOOLS_FALL]).mana_pool(mana![3, U]), P2]);
    let [djinn] = game.player(p1).cards_in(HAND).exactly::<1>(DJINN_OF_FOOLS_FALL)?;

    game.act(p1, actions::Action::Plot(*djinn))?;

    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotPlot { card: *djinn }),
        "702.170a: during your main phase only"
    );
    assert!(game.card(djinn).is_in(HAND).of(p1), "still in hand");
    assert_eq!(game.mana_pool(p1), mana![3, U], "nothing was paid");
    Ok(())
}

#[test]
fn plotting_on_an_opponents_turn_is_refused() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
        P1.hand([DJINN_OF_FOOLS_FALL]).mana_pool(mana![3, U]),
        P2.active(),
    ]);
    let [djinn] = game.player(p1).cards_in(HAND).exactly::<1>(DJINN_OF_FOOLS_FALL)?;

    game.play([p2.pass_priority()])?;
    game.act(p1, actions::Action::Plot(*djinn))?;

    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotPlot { card: *djinn }),
        "116.2k: during their own turn"
    );
    assert!(game.card(djinn).is_in(HAND).of(p1), "still in hand");
    assert_eq!(game.mana_pool(p1), mana![3, U], "nothing was paid");
    Ok(())
}

#[test]
fn plotting_with_a_non_empty_stack_is_refused() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([DJINN_OF_FOOLS_FALL, LIGHTNING_BOLT]).mana_pool(mana![3, U, R]),
        P2,
    ]);
    let [djinn] = game.player(p1).cards_in(HAND).exactly::<1>(DJINN_OF_FOOLS_FALL)?;
    let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;

    game.play([p1.cast(bolt).targeting(p2)])?;
    assert!(game.stack().has(LIGHTNING_BOLT), "the stack is not empty");
    game.act(p1, actions::Action::Plot(*djinn))?;

    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotPlot { card: *djinn }),
        "702.170a: while the stack is empty"
    );
    assert!(game.card(djinn).is_in(HAND).of(p1), "still in hand");
    assert_eq!(
        game.mana_pool(p1),
        mana![3, U],
        "only the bolt was paid for"
    );
    Ok(())
}

#[test]
fn a_plotted_card_can_be_cast_next_turn_without_paying_its_mana_cost() -> TestResult {
    let (mut game, [p1, p2]) =
        MockGame::new([P1.hand([DJINN_OF_FOOLS_FALL]).mana_pool(mana![3, U]), P2]);
    let [djinn] = game.player(p1).cards_in(HAND).exactly::<1>(DJINN_OF_FOOLS_FALL)?;
    game.play([p1.plot(djinn)])?;
    let [exiled] = game.player(p1).cards_in(EXILE).exactly::<1>(DJINN_OF_FOOLS_FALL)?;

    for _ in 0..200 {
        if game.turn().number == 3 && game.turn().step == turns::Step::PrecombatMain {
            break;
        }
        game.pass_priority()?;
    }
    assert_eq!(game.turn().number, 3, "reached turn 3");
    assert_eq!(game.turn().step, turns::Step::PrecombatMain);
    assert_eq!(
        game.mana_pool(p1),
        cards::ManaPool::EMPTY,
        "no mana to cast with"
    );

    game.act(
        p1,
        actions::Action::from_cast_in_form(*exiled, magic_vocabulary::terms::CastForm::Normal),
    )?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotCast { spell: *exiled }),
        "702.170d: from exile only without paying its mana cost (601.2b announcement)"
    );
    assert!(
        game.card(exiled).is_in(EXILE).of(p1),
        "still plotted in exile"
    );

    game.play([p1.cast_in_form(exiled, PLOT_FORM)])?;
    let [on_stack] = game.stack().exactly::<1>(DJINN_OF_FOOLS_FALL)?;
    assert_eq!(
        game.mana_pool(p1),
        cards::ManaPool::EMPTY,
        "702.170d: paid nothing"
    );
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    let [on_battlefield] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DJINN_OF_FOOLS_FALL)?;
    assert_eq!(
        game.pt(on_battlefield),
        Some(crate::pt!(4, 3)),
        "the Djinn, cast without paying its mana cost"
    );
    let _ = on_stack;
    Ok(())
}

#[test]
fn a_plotted_card_cannot_be_cast_on_the_turn_it_became_plotted() -> TestResult {
    let (mut game, [p1, _p2]) =
        MockGame::new([P1.hand([DJINN_OF_FOOLS_FALL]).mana_pool(mana![3, U]), P2]);
    let [djinn] = game.player(p1).cards_in(HAND).exactly::<1>(DJINN_OF_FOOLS_FALL)?;
    game.play([p1.plot(djinn)])?;
    let [exiled] = game.player(p1).cards_in(EXILE).exactly::<1>(DJINN_OF_FOOLS_FALL)?;

    game.act(p1, actions::Action::from_cast_in_form(*exiled, PLOT_FORM))?;

    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotCast { spell: *exiled }),
        "702.170d: during any turn after the turn in which it became plotted"
    );
    assert!(
        game.card(exiled).is_in(EXILE).of(p1),
        "still plotted in exile"
    );
    Ok(())
}

#[test]
fn a_plotted_card_cannot_be_cast_outside_its_owners_main_phase() -> TestResult {
    let (mut game, [p1, p2]) =
        MockGame::new([P1.hand([DJINN_OF_FOOLS_FALL]).mana_pool(mana![3, U]), P2]);
    let [djinn] = game.player(p1).cards_in(HAND).exactly::<1>(DJINN_OF_FOOLS_FALL)?;
    game.play([p1.plot(djinn)])?;
    let [exiled] = game.player(p1).cards_in(EXILE).exactly::<1>(DJINN_OF_FOOLS_FALL)?;

    for _ in 0..200 {
        if game.turn().number == 2 && game.turn().step == turns::Step::PrecombatMain {
            break;
        }
        game.pass_priority()?;
    }
    assert_eq!(game.turn().number, 2, "reached the opponent's turn");
    assert_eq!(game.turn().step, turns::Step::PrecombatMain);
    game.play([p2.pass_priority()])?;
    game.act(p1, actions::Action::from_cast_in_form(*exiled, PLOT_FORM))?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotCast { spell: *exiled }),
        "702.170d: during their main phase (their turn)"
    );
    assert!(
        game.card(exiled).is_in(EXILE).of(p1),
        "still plotted in exile"
    );

    for _ in 0..200 {
        if game.turn().number == 3 && game.turn().step == turns::Step::DeclareAttackers {
            break;
        }
        game.pass_priority()?;
    }
    assert_eq!(game.turn().number, 3);
    assert_eq!(game.turn().step, turns::Step::DeclareAttackers);
    game.act(p1, actions::Action::from_cast_in_form(*exiled, PLOT_FORM))?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotCast { spell: *exiled }),
        "702.170d: during their main phase, not combat"
    );
    assert!(
        game.card(exiled).is_in(EXILE).of(p1),
        "still plotted in exile"
    );
    Ok(())
}

#[test]
fn a_plotted_card_cannot_be_cast_with_a_non_empty_stack() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([MOUNTAIN])
            .hand([DJINN_OF_FOOLS_FALL, LIGHTNING_BOLT])
            .mana_pool(mana![3, U]),
        P2,
    ]);
    let [mountain] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MOUNTAIN)?;
    let [djinn] = game.player(p1).cards_in(HAND).exactly::<1>(DJINN_OF_FOOLS_FALL)?;
    let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
    game.play([p1.plot(djinn)])?;
    let [exiled] = game.player(p1).cards_in(EXILE).exactly::<1>(DJINN_OF_FOOLS_FALL)?;

    for _ in 0..200 {
        if game.turn().number == 3 && game.turn().step == turns::Step::PrecombatMain {
            break;
        }
        game.pass_priority()?;
    }
    assert_eq!(game.turn().number, 3, "reached turn 3");
    assert_eq!(game.turn().step, turns::Step::PrecombatMain);
    game.play([
        p1.activate_ability(mountain.ability()),
        p1.cast(bolt).targeting(p2),
    ])?;
    game.act(p1, actions::Action::from_cast_in_form(*exiled, PLOT_FORM))?;

    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotCast { spell: *exiled }),
        "702.170d: while the stack is empty"
    );
    assert!(
        game.card(exiled).is_in(EXILE).of(p1),
        "still plotted in exile"
    );
    Ok(())
}

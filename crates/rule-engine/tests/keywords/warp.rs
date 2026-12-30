use crate::HAND;
use crate::actions;
use crate::mana;
use crate::stack;
use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, EXILE};
use magic_vocabulary::terms;

#[test]
fn casting_in_the_warp_form_pays_warp_without_being_asked_again() -> TestResult {
    let (mut game, [p1, ..]) = MockGame::new([P1.hand([BYGONE_COLOSSUS]).mana_pool(mana![12]), P2]);
    let [colossus] = game.player(p1).cards_in(HAND).exactly::<1>(BYGONE_COLOSSUS)?;
    game.play([p1.cast_in_form(
        colossus,
        terms::CastForm::Alternative(terms::KeywordId("702.185a/warp"), 0),
    )])?;
    assert!(
        game.pending_choice().is_none(),
        "601.2b: the announced warp form is not re-asked"
    );
    assert_eq!(
        game.mana_pool(p1),
        mana![9],
        "the {{3}} warp cost, not the {{9}} mana cost"
    );
    let [on_stack] = game.stack().exactly::<1>(BYGONE_COLOSSUS)?;
    let alternative = game
        .app
        .world()
        .get::<stack::CastWithAlternativeCost>(*on_stack)
        .cloned()
        .expect("warp cast should be marked with its alternative cost");
    assert_eq!(alternative.id, terms::KeywordId("702.185a/warp"));
    assert_eq!(alternative.from, Some(terms::ZoneName::Hand));
    Ok(())
}

#[test]
fn a_warped_creature_is_exiled_at_the_next_end_step_and_may_be_cast_again_from_exile() -> TestResult
{
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([BYGONE_COLOSSUS])
            .battlefield([
                MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                MOUNTAIN,
            ])
            .mana_pool(mana![3]),
        P2,
    ]);
    let [colossus] = game.player(p1).cards_in(HAND).exactly::<1>(BYGONE_COLOSSUS)?;
    game.play([p1.cast(colossus).accept()])?;
    game.tick();
    game.tick();
    assert_eq!(
        game.last_rejection(),
        None,
        "accepting warp: {:?}",
        game.last_rejection()
    );
    assert_eq!(game.mana_pool(p1), mana![], "the {{3}} warp cost");
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    let [colossus] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BYGONE_COLOSSUS)?;
    assert_eq!(
        game.stack().count(),
        0,
        "702.185a: no ability is on the stack as the warped permanent enters; the delayed trigger is already created"
    );
    assert_eq!(
        game.with_query::<&stack::DelayedTrigger, _>(|found| found.iter().count()),
        1,
        "702.185a: the delayed exile trigger was created as the spell resolved"
    );
    game.play([p1.pass_to(turns::Step::End), p2.pass_to(turns::Step::End)])?;
    game.pass_priority()?;
    assert!(game.trigger_sources().contains(&colossus.into()));
    game.pass_priority()?;
    game.pass_priority()?;
    game.pass_priority()?;
    game.pass_priority()?;
    assert!(game.moved(colossus).to(EXILE).of(p1));
    let [exiled_early] = game.player(p1).cards_in(EXILE).exactly::<1>(BYGONE_COLOSSUS)?;
    let err = game.play([p1.cast(exiled_early)]).unwrap_err();
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotCast {
            spell: exiled_early.into()
        }),
        "702.185a: not castable until the current turn has ended"
    );

    for _ in 0..40 {
        let turn = *game.turn();
        if turn.number == 3 && turn.active == p1.id && turn.step == turns::Step::PrecombatMain {
            break;
        }
        game.pass_priority_all()?;
    }
    let mountains = game.player(p1).cards_in(BATTLEFIELD).exactly::<9>(MOUNTAIN)?;
    for mountain in mountains {
        game.play([p1.activate_ability(mountain.ability())])?;
    }
    let [exiled] = game.player(p1).cards_in(EXILE).exactly::<1>(BYGONE_COLOSSUS)?;
    game.play([p1.cast(exiled).pass_priority(), p2.pass_priority()])?;
    assert_eq!(
        game.mana_pool(p1),
        mana![],
        "the {{9}} mana cost from exile"
    );
    game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BYGONE_COLOSSUS)?;
    game.play([
        p1.pass_to(turns::Step::End),
        p2.pass_to(turns::Step::End),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;
    game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BYGONE_COLOSSUS)?;
    Ok(())
}

#[test]
fn a_warp_card_in_exile_that_was_not_warped_cannot_be_cast_from_exile() -> TestResult {
    let (mut game, [p1, _p2]) =
        MockGame::new([P1.exile([BYGONE_COLOSSUS]).mana_pool(mana![9]), P2]);
    let [exiled] = game.player(p1).cards_in(EXILE).exactly::<1>(BYGONE_COLOSSUS)?;
    let err = game.play([p1.cast(exiled)]).unwrap_err();
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotCast {
            spell: exiled.into()
        })
    );
    assert!(game.card(exiled).is_in(EXILE).of(p1));
    assert_eq!(game.mana_pool(p1), mana![9]);
    Ok(())
}

use crate::BATTLEFIELD;
use crate::GRAVEYARD;
use crate::HAND;
use crate::ORDER_TRIGGERS;
use crate::actions;
use crate::mana;
use crate::stack;
use crate::testing::*;
use crate::turns;

#[test]
fn a_blitzed_creature_is_sacrificed_at_the_next_end_step_and_its_owner_draws_a_card() -> TestResult
{
    let (mut game, [p1, p2]) = MockGame::new([P1.hand([GIRDER_GOONS]).mana_pool(mana![3, B]), P2]);
    let [goons] = game.player(p1).cards_in(HAND).exactly::<1>(GIRDER_GOONS)?;
    game.play([p1.cast(goons).accept()])?;
    game.tick();
    game.tick();
    assert_eq!(game.last_rejection(), None, "accepting blitz");
    assert_eq!(game.mana_pool(p1), mana![]);
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    let [goons] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GIRDER_GOONS)?;
    assert_eq!(
        game.stack().count(),
        0,
        "702.152a: no ability is on the stack as the blitzed permanent enters; the delayed trigger is already created"
    );
    assert_eq!(
        game.with_query::<&stack::DelayedTrigger, _>(|found| found.iter().count()),
        1,
        "702.152a: the delayed sacrifice trigger was created as the spell resolved"
    );
    game.play([p1.pass_priority(), p2.pass_priority()])?;

    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([goons]),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;
    assert_eq!(game.life(p2), 16);

    game.play([p1.pass_to(turns::Step::End), p2.pass_to(turns::Step::End)])?;
    game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GIRDER_GOONS)?;
    game.pass_priority()?;
    assert!(game.trigger_sources().contains(&goons.into()));
    game.pass_priority()?;
    game.pass_priority()?;
    assert!(game.moved(goons).to(GRAVEYARD).of(p1));
    let Some(actions::Choice::Pick(choice)) =
        game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
    else {
        panic!("expected P1 to be asked to order their triggers");
    };
    assert_eq!(choice.id, ORDER_TRIGGERS);
    let instances: Vec<_> = choice.fixed().unwrap().iter().copied().collect();
    assert_eq!(instances.len(), 2);
    game.play([p1.order_triggers([instances[0], instances[1]])])?;
    game.pass_priority()?;
    game.pass_priority()?;
    game.pass_priority()?;
    game.pass_priority()?;
    game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
    let [rogue] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ROGUE_TOKEN)?;
    assert!(game.is_tapped(rogue));
    Ok(())
}

#[test]
fn a_creature_cast_for_its_mana_cost_rather_than_blitz_stays_on_the_battlefield() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([P1.hand([GIRDER_GOONS]).mana_pool(mana![4, B]), P2]);
    let [goons] = game.player(p1).cards_in(HAND).exactly::<1>(GIRDER_GOONS)?;
    game.play([p1.cast(goons).decline()])?;
    game.tick();
    game.tick();
    assert_eq!(game.last_rejection(), None, "declining blitz");
    assert_eq!(game.mana_pool(p1), mana![]);
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GIRDER_GOONS)?;
    assert_eq!(
        game.with_query::<&stack::DelayedTrigger, _>(|found| found.iter().count()),
        0,
        "702.152a: no delayed sacrifice trigger is created when the blitz cost was not paid"
    );
    game.play([
        p1.pass_to(turns::Step::End),
        p2.pass_to(turns::Step::End),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;
    game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GIRDER_GOONS)?;
    assert!(game.player(p1).cards_in(HAND).is_empty());
    Ok(())
}

#[test]
fn multiple_instances_of_blitz_each_refer_to_their_own_payment() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([P1.hand([GARY_GOONS]).mana_pool(mana![1, B]), P2]);
    let [goons] = game.player(p1).cards_in(HAND).exactly::<1>(GARY_GOONS)?;
    game.play([p1.cast(goons).decline()])?;
    game.play([p1.accept()])?;
    assert_eq!(game.last_rejection(), None, "702.152b: second blitz paid");
    assert_eq!(game.mana_pool(p1), mana![]);
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    let [goons] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GARY_GOONS)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([goons]),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;
    assert_eq!(game.life(p2), 16, "702.152a: blitzed this turn has haste");
    game.play([p1.pass_to(turns::Step::End), p2.pass_to(turns::Step::End)])?;
    game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GARY_GOONS)?;
    game.pass_priority()?;
    assert!(game.trigger_sources().contains(&goons.into()));
    game.pass_priority()?;
    game.pass_priority()?;
    assert!(game.moved(goons).to(GRAVEYARD).of(p1));
    for _ in 0..4 {
        game.pass_priority()?;
    }
    game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
    Ok(())
}

#[test]
fn casting_the_second_blitz_by_its_announced_form_pays_only_that_blitz() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([P1.hand([GARY_GOONS]).mana_pool(mana![1, B]), P2]);
    let [goons] = game.player(p1).cards_in(HAND).exactly::<1>(GARY_GOONS)?;
    game.play([p1.cast_in_form(
        goons,
        magic_vocabulary::terms::CastForm::Alternative(
            magic_vocabulary::terms::KeywordId("702.152a/blitz"),
            1,
        ),
    )])?;
    assert_eq!(
        game.last_rejection(),
        None,
        "702.152b: second blitz is payable"
    );
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GARY_GOONS)?;
    assert_eq!(game.mana_pool(p1), mana![]);
    Ok(())
}

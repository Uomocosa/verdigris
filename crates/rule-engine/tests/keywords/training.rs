use super::exalted::TEST_ENLIST_RIDER;
use crate::actions;
use crate::counters;
use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, PLUS_ONE_PLUS_ONE};
use bevy::prelude::Entity;

#[test]
fn training_puts_a_counter_on_the_attacker_with_a_greater_power_attacker() -> TestResult {
    const GRYFF_RIDER: Card = Card::from_reference(magic_vocabulary::testing::GRYFF_RIDER);
    let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([GRYFF_RIDER, WATCHWOLF]), P2]);
    let [rider] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRYFF_RIDER)?;
    let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([rider, wolf]),
    ])?;
    assert!(game.trigger_sources().contains(&rider.into()));
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.pass_priority()?;
    assert_eq!(
        game.get::<counters::Counters>(rider).map(|held| held.get(PLUS_ONE_PLUS_ONE)),
        Some(1)
    );

    let (mut game, [p1, p2]) =
        MockGame::new([P1.battlefield([GRYFF_RIDER, GRIZZLY_BEARS, ROGUE_KAVU]), P2]);
    let [rider] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRYFF_RIDER)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [kavu] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ROGUE_KAVU)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([rider, bears, kavu]),
    ])?;
    let no_triggers: [Entity; 0] = [];
    assert_eq!(game.trigger_sources(), no_triggers);
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.pass_priority()?;
    assert!(
        game.get::<counters::Counters>(rider).is_none_or(|held| held.get(PLUS_ONE_PLUS_ONE) == 0)
    );

    let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([GRYFF_RIDER]), P2]);
    let [rider] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRYFF_RIDER)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([rider]),
    ])?;
    assert_eq!(game.trigger_sources(), no_triggers);
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.pass_priority()?;
    assert!(
        game.get::<counters::Counters>(rider).is_none_or(|held| held.get(PLUS_ONE_PLUS_ONE) == 0)
    );

    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GRYFF_RIDER, TEST_ENLIST_RIDER, GRIZZLY_BEARS]),
        P2,
    ]);
    let [rider] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRYFF_RIDER)?;
    let [wolfrider] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_ENLIST_RIDER)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([rider, wolfrider]),
    ])?;
    assert!(
        !game.is_attacking(rider),
        "508.1k: no chosen creature becomes attacking while an attack cost is open"
    );
    game.act(p1, actions::Action::Choose(vec![]))?;
    assert!(game.is_attacking(rider) && game.is_attacking(wolfrider));
    assert!(
        game.trigger_sources().contains(&rider.into()),
        "702.149a: training triggers: a greater-power creature attacks with the Rider"
    );
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.pass_priority()?;
    assert_eq!(
        game.get::<counters::Counters>(rider).map(|held| held.get(PLUS_ONE_PLUS_ONE)),
        Some(1)
    );
    Ok(())
}

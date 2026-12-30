use crate::actions;
use crate::pt;
use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, ORDER_TRIGGERS};
use bevy::prelude::Entity;

#[test]
fn melee_pumps_for_each_opponent_attacked() -> TestResult {
    const WINGS_OF_THE_GUARD: Card =
        Card::from_reference(magic_vocabulary::testing::WINGS_OF_THE_GUARD);
    const ADRIANA_CAPTAIN_OF_THE_GUARD: Card =
        Card::from_reference(magic_vocabulary::testing::ADRIANA_CAPTAIN_OF_THE_GUARD);
    let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([WINGS_OF_THE_GUARD]), P2]);
    let [wings] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WINGS_OF_THE_GUARD)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([wings]),
    ])?;
    assert!(game.trigger_sources().contains(&wings.into()));
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.pass_priority()?;
    assert_eq!(game.pt(wings), Some(pt!(2, 2)));

    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([WINGS_OF_THE_GUARD, GRIZZLY_BEARS, GRIZZLY_BEARS]),
        P2,
    ]);
    let [wings] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WINGS_OF_THE_GUARD)?;
    let [bears_1, bears_2] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([wings, bears_1, bears_2]),
    ])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.pass_priority()?;
    assert_eq!(game.pt(wings), Some(pt!(2, 2)));

    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([WINGS_OF_THE_GUARD, ADRIANA_CAPTAIN_OF_THE_GUARD]),
        P2,
    ]);
    let [wings] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WINGS_OF_THE_GUARD)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([wings]),
    ])?;
    let Some(actions::Choice::Pick(choice)) = game.pending_choice() else {
        panic!("expected P1 to order the two melee triggers (603.3b)");
    };
    assert_eq!(choice.id, ORDER_TRIGGERS);
    let instances: Vec<Entity> = choice.fixed().unwrap().iter().copied().collect();
    assert_eq!(
        instances.len(),
        2,
        "702.121b: Wings' own melee and the melee Adriana gives it each trigger"
    );
    game.play([p1.order_triggers([instances[0], instances[1]])])?;
    let wings_entity: Entity = wings.into();
    assert_eq!(
        game.trigger_sources().iter().filter(|source| **source == wings_entity).count(),
        2
    );
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.pass_priority()?;
    assert_eq!(
        game.pt(wings),
        Some(pt!(3, 3)),
        "1/1 with two melee instances, one opponent attacked: +1/+1 each"
    );
    Ok(())
}

#[test]
#[ignore = "needs 802.2 multi-defender: declare attackers takes one defending player"]
fn melee_counts_each_opponent_attacked_this_combat() -> TestResult {
    const WINGS_OF_THE_GUARD: Card =
        Card::from_reference(magic_vocabulary::testing::WINGS_OF_THE_GUARD);
    let (mut game, [p1, p2, p3]) = MockGame::new([P1.battlefield([WINGS_OF_THE_GUARD]), P2, P3]);
    let [wings] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WINGS_OF_THE_GUARD)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p3.pass_to(turns::Step::DeclareAttackers),
        p1.choose_defending_player(p2),
    ])?;
    game.play([p1.declare_attackers([wings])])?;
    game.play([p1.pass_priority(), p2.pass_priority(), p3.pass_priority()])?;
    assert_eq!(game.pt(wings), Some(pt!(3, 2)));
    Ok(())
}

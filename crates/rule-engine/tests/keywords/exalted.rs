use crate::actions;
use crate::cards;
use crate::cost;
use crate::pt;
use crate::testing::prelude::enlist;
use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, ORDER_TRIGGERS};
use bevy::prelude::Entity;

pub(super) const TEST_ENLIST_RIDER: Card = Card {
    name: TestCardName("Test Enlist Rider"),
    definition: || cards::creature("Test Enlist Rider", cost![2, R], pt!(3, 3)).keyword(enlist()),
};

#[test]
fn exalted_pumps_a_creature_that_attacks_alone_once_per_instance() -> TestResult {
    const AKRASAN_SQUIRE: Card = Card::from_reference(magic_vocabulary::testing::AKRASAN_SQUIRE);
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([AKRASAN_SQUIRE, AKRASAN_SQUIRE, GRIZZLY_BEARS, GRIZZLY_BEARS]),
        P2,
    ]);
    let [bears_1, bears_2] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([bears_1]),
    ])?;
    if let Some(actions::Choice::Pick(choice)) =
        game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
    {
        assert_eq!(choice.id, ORDER_TRIGGERS);
        let instances: Vec<Entity> = choice.fixed().unwrap().iter().copied().collect();
        assert_eq!(instances.len(), 2);
        game.play([p1.order_triggers([instances[0], instances[1]])])?;
    }
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.pass_priority()?;
    assert_eq!(game.pt(bears_1), Some(pt!(4, 4)));
    assert_eq!(game.pt(bears_2), Some(pt!(2, 2)));

    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([AKRASAN_SQUIRE, GRIZZLY_BEARS, GRIZZLY_BEARS]),
        P2,
    ]);
    let [bears_1, bears_2] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([bears_1, bears_2]),
    ])?;
    let no_triggers: [Entity; 0] = [];
    assert_eq!(game.trigger_sources(), no_triggers);
    assert!(game.app.world().resource::<actions::PendingChoice>().is_none());
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert_eq!(game.pt(bears_1), Some(pt!(2, 2)));
    assert_eq!(game.pt(bears_2), Some(pt!(2, 2)));

    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([
            TEST_ATTACK_ALONE,
            AKRASAN_SQUIRE,
            AKRASAN_SQUIRE,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
        ]),
        P2,
    ]);
    let [bears_1, bears_2] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([bears_1, bears_2]),
    ])?;
    let Some(actions::Choice::Pick(choice)) =
        game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
    else {
        panic!("each Bears counts as attacking alone: four exalted triggers to order");
    };
    assert_eq!(choice.id, ORDER_TRIGGERS);
    let instances: Vec<Entity> = choice.fixed().unwrap().iter().copied().collect();
    assert_eq!(instances.len(), 4);
    game.play([p1.order_triggers([instances[0], instances[1], instances[2], instances[3]])])?;
    for _ in 0..4 {
        game.play([p1.pass_priority(), p2.pass_priority()])?;
    }
    game.tick();
    assert_eq!(game.pt(bears_1), Some(pt!(4, 4)));
    assert_eq!(game.pt(bears_2), Some(pt!(4, 4)));

    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([AKRASAN_SQUIRE, TEST_ENLIST_RIDER, GRIZZLY_BEARS, WATCHWOLF]),
        P2,
    ]);
    let [wolfrider] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_ENLIST_RIDER)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([wolfrider, bears]),
    ])?;
    assert!(
        !game.is_attacking(bears),
        "508.1k: no chosen creature becomes attacking while an attack cost is open"
    );
    game.act(p1, actions::Action::Choose(vec![]))?;
    assert!(game.is_attacking(wolfrider) && game.is_attacking(bears));
    let no_triggers: [Entity; 0] = [];
    assert_eq!(
        game.trigger_sources(),
        no_triggers,
        "702.83b: two creatures were declared, so the Bears does not attack alone"
    );
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert_eq!(game.pt(bears), Some(pt!(2, 2)));
    Ok(())
}

#[test]
fn exalted_on_an_opponents_permanent_does_not_trigger_for_a_lone_attacker() -> TestResult {
    const AKRASAN_SQUIRE: Card = Card::from_reference(magic_vocabulary::testing::AKRASAN_SQUIRE);
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS]),
        P2.battlefield([AKRASAN_SQUIRE]),
    ]);
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([bears]),
    ])?;
    let no_triggers: [Entity; 0] = [];
    assert_eq!(game.trigger_sources(), no_triggers);
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert_eq!(game.pt(bears), Some(pt!(2, 2)));
    Ok(())
}

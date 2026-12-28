use crate::BATTLEFIELD;
use crate::actions;
use crate::cards;
use crate::cost;
use crate::prelude::*;
use crate::testing::*;
use crate::turns;

const BENALISH_FAITHBONDER: Card = Card {
    name: TestCardName("Benalish Faithbonder"),
    definition: || {
        cards::creature("Benalish Faithbonder", cost![1, W], pt!(1, 3))
            .keyword(vigilance())
            .keyword(enlist())
    },
};
const ENLISTS_TWICE_GOBLIN: Card = Card {
    name: TestCardName("Enlist Twice Goblin"),
    definition: || {
        cards::creature("Enlist Twice Goblin", cost![1, W], pt!(1, 3))
            .keyword(vigilance())
            .keyword(enlist())
            .keyword(enlist())
    },
};
const HILL_GIANT: Card = Card {
    name: TestCardName("Hill Giant"),
    definition: || cards::creature("Hill Giant", cost![3, R], pt!(3, 3)),
};

#[test]
fn enlist_taps_a_non_attacking_creature_and_adds_its_power_until_end_of_turn() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([ENLISTS_TWICE_GOBLIN, GRIZZLY_BEARS, HILL_GIANT]),
        P2,
    ]);
    let [faithbonder] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ENLISTS_TWICE_GOBLIN)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [giant] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HILL_GIANT)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([faithbonder]),
    ])?;
    game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
    assert!(
        game.is_tapped(bears),
        "508.1j: the first enlist cost is paid before the creature attacks"
    );
    assert!(
        !game.is_attacking(faithbonder),
        "508.1g-j: the creature becomes attacking (508.1k) only after every cost is paid"
    );
    game.act(p1, actions::Action::Choose(vec![giant.into()]))?;
    assert_eq!(
        game.pt(faithbonder),
        Some(pt!(1, 3)),
        "702.154a: the when-you-do pump is a triggered ability, not applied when the cost is paid"
    );
    let Some(actions::Choice::Pick(pick)) = game.pending_choice() else {
        panic!("702.154d: two enlist triggers wait for their order");
    };
    let instances: Vec<_> = pick.fixed().unwrap().iter().copied().collect();
    assert_eq!(instances.len(), 2, "702.154d: each instance triggers once");
    game.play([p1.order_triggers([instances[0], instances[1]])])?;
    assert!(
        game.stack().has_trigger(ENLISTS_TWICE_GOBLIN.trigger()),
        "702.154a: the when-you-do pump is a triggered ability on the stack"
    );
    while game.stack().count() > 0 {
        game.pass_priority()?;
    }
    assert_eq!(
        game.pt(faithbonder),
        Some(pt!(6, 3)),
        "702.154a: resolving both pumps gives +2/+0 and +3/+0"
    );
    assert!(
        game.is_attacking(faithbonder),
        "702.154a: the enlisting creature attacks"
    );
    assert!(
        game.is_tapped(bears),
        "702.154a: the first enlisted creature is tapped as the cost"
    );
    assert!(
        game.is_tapped(giant),
        "702.154d: the second instance of enlist asks and taps its own creature"
    );
    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;
    assert_eq!(
        game.life(p2),
        14,
        "702.154d: +2/+0 from the Grizzly Bears and +3/+0 from the Hill Giant until end of turn \
         (1 base + 2 + 3)"
    );
    Ok(())
}

#[test]
fn enlist_each_attacker_asks_for_its_own_creature() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([
            BENALISH_FAITHBONDER,
            BENALISH_FAITHBONDER,
            GRIZZLY_BEARS,
            HILL_GIANT,
        ]),
        P2,
    ]);
    let [first, second] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(BENALISH_FAITHBONDER)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [giant] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HILL_GIANT)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([first, second]),
    ])?;
    let Some(actions::Choice::Pick(pick)) = game.pending_choice() else {
        panic!("702.154a: each enlist attacker is asked");
    };
    let offered = pick.fixed().unwrap();
    assert!(
        offered.contains(&*bears) && offered.contains(&*giant),
        "702.154a: untapped creatures you control are offered"
    );
    assert!(
        !offered.contains(&*first) && !offered.contains(&*second),
        "702.154a: a creature you chose to attack with is not offered, vigilance or not"
    );
    game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
    game.act(p1, actions::Action::Choose(vec![giant.into()]))?;
    assert_eq!(
        game.last_rejection(),
        None,
        "702.154a: the second attacker's ask is answered"
    );
    assert_eq!(
        game.pt(first),
        Some(pt!(1, 3)),
        "702.154a: the pumps are triggered abilities, not applied when the costs are paid"
    );
    let Some(actions::Choice::Pick(pick)) = game.pending_choice() else {
        panic!("702.154a: two enlist triggers wait for their order");
    };
    let instances: Vec<_> = pick.fixed().unwrap().iter().copied().collect();
    assert_eq!(instances.len(), 2, "702.154a: each attacker triggers once");
    game.play([p1.order_triggers([instances[0], instances[1]])])?;
    while game.stack().count() > 0 {
        game.pass_priority()?;
    }
    assert_eq!(
        game.pt(first),
        Some(pt!(3, 3)),
        "702.154a: +2/+0 from the bears"
    );
    assert_eq!(
        game.pt(second),
        Some(pt!(4, 3)),
        "702.154a: +3/+0 from the Hill Giant"
    );
    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;
    assert_eq!(
        game.life(p2),
        13,
        "702.154a: each attacker gets its own creature's power: 1+2 and 1+3 (life 20 - 7)"
    );
    Ok(())
}

#[test]
fn enlist_a_creature_tapped_for_one_attacker_gives_no_bonus_to_the_next() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([BENALISH_FAITHBONDER, BENALISH_FAITHBONDER, GRIZZLY_BEARS]),
        P2,
    ]);
    let [first, second] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(BENALISH_FAITHBONDER)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([first, second]),
    ])?;
    game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
    game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
    assert_eq!(
        game.last_rejection(),
        None,
        "702.154c: the same creature is accepted"
    );
    game.tick();
    assert!(
        game.stack().has_trigger(BENALISH_FAITHBONDER.trigger()),
        "702.154a: only the paid enlist's pump is a triggered ability on the stack"
    );
    while game.stack().count() > 0 {
        game.pass_priority()?;
    }
    assert_eq!(
        game.pt(first),
        Some(pt!(3, 3)),
        "702.154a: the first attacker gets the bears' power"
    );
    assert_eq!(
        game.pt(second),
        Some(pt!(1, 3)),
        "701.26a: the tapped bears give the second attacker no bonus"
    );
    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;
    assert_eq!(
        game.life(p2),
        16,
        "701.26a: a creature tapped for one enlist gives no bonus to the next (life 20 - 3 - 1)"
    );
    Ok(())
}

use crate::counters;
use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, PLUS_ONE_PLUS_ONE};
use bevy::prelude::Entity;

#[test]
fn dethrone_puts_a_counter_only_when_attacking_the_player_with_most_life() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([MARCHESAS_EMISSARY]), P2]);
    let [emissary] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MARCHESAS_EMISSARY)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([emissary]),
    ])?;
    assert!(game.trigger_sources().contains(&emissary.into()));
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.pass_priority()?;
    assert_eq!(
        game.get::<counters::Counters>(emissary).map(|held| held.get(PLUS_ONE_PLUS_ONE)),
        Some(1)
    );

    let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([MARCHESAS_EMISSARY]), P2.life(10)]);
    let [emissary] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MARCHESAS_EMISSARY)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([emissary]),
    ])?;
    let no_triggers: [Entity; 0] = [];
    assert_eq!(game.trigger_sources(), no_triggers);
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.pass_priority()?;
    assert!(
        game.get::<counters::Counters>(emissary)
            .is_none_or(|held| held.get(PLUS_ONE_PLUS_ONE) == 0)
    );

    let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([MARCHESAS_EMISSARY]), P2.life(25)]);
    let [emissary] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MARCHESAS_EMISSARY)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([emissary]),
    ])?;
    assert!(game.trigger_sources().contains(&emissary.into()));
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.pass_priority()?;
    assert_eq!(
        game.get::<counters::Counters>(emissary).map(|held| held.get(PLUS_ONE_PLUS_ONE)),
        Some(1)
    );
    Ok(())
}

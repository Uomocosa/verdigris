use crate::BATTLEFIELD;
use crate::HAND;
use crate::SOLVED;
use crate::cards;
use crate::testing::*;
use crate::turns;

#[test]
fn solved_triggered_ability_triggers_at_your_upkeep() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([CASE_OF_THE_CRIMSON_PULSE]), P2]);
    let [case] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CASE_OF_THE_CRIMSON_PULSE)?;
    game.play([p1.pass_to(turns::Step::End), p2.pass_to(turns::Step::End)])?;
    game.pass_priority_all()?;
    assert!(
        game.get::<cards::Designations>(case).is_some_and(|held| held.contains(SOLVED)),
        "719.3a: solved at the first end step"
    );
    game.play([p1.end_turn()])?;
    for _ in 0..200 {
        if game.trigger_sources().contains(&case.into()) {
            break;
        }
        game.pass_priority()?;
    }
    assert!(
        game.trigger_sources().contains(&case.into()),
        "702.169c: the solved ability triggers at your upkeep"
    );
    game.pass_priority_all()?;
    game.tick();
    game.tick();
    assert_eq!(
        game.player(p1).cards_in(HAND).count(),
        2,
        "702.169c: discard your hand (none), then draw two cards"
    );
    Ok(())
}

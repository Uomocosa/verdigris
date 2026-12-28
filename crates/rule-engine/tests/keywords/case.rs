use crate::BATTLEFIELD;
use crate::SOLVED;
use crate::cards;
use crate::testing::*;
use crate::turns;

#[test]
fn case_becomes_solved_at_your_end_step_when_its_condition_holds() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([CASE_OF_THE_CRIMSON_PULSE]), P2]);
    let [case] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CASE_OF_THE_CRIMSON_PULSE)?;
    game.play([p1.pass_to(turns::Step::End), p2.pass_to(turns::Step::End)])?;
    game.pass_priority_all()?;
    assert!(
        game.get::<cards::Designations>(case).is_some_and(|held| held.contains(SOLVED)),
        "719.3a: an empty hand at your end step solves the Case"
    );
    Ok(())
}

#[test]
fn case_is_not_solved_at_your_end_step_when_its_condition_fails() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([GRIZZLY_BEARS]).battlefield([CASE_OF_THE_CRIMSON_PULSE]),
        P2,
    ]);
    let [case] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CASE_OF_THE_CRIMSON_PULSE)?;
    game.play([p1.pass_to(turns::Step::End), p2.pass_to(turns::Step::End)])?;
    game.pass_priority_all()?;
    assert!(
        !game.get::<cards::Designations>(case).is_some_and(|held| held.contains(SOLVED)),
        "719.3a: a card in hand at your end step does not solve the Case"
    );
    game.play([p1.end_turn()])?;
    for _ in 0..200 {
        if game.trigger_sources().contains(&case.into()) {
            break;
        }
        game.pass_priority()?;
    }
    assert!(
        !game.get::<cards::Designations>(case).is_some_and(|held| held.contains(SOLVED)),
        "702.169a: still not solved at the next upkeep"
    );
    assert!(
        !game.trigger_sources().contains(&case.into()),
        "702.169a: not solved, no ability"
    );
    Ok(())
}

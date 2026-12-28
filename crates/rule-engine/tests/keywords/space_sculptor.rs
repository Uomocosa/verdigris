use crate::testing::*;

#[test]
#[ignore = "known bug: two creatures per player make six sector questions instead of four, because an answered creature is asked again before its designation is applied; expected: 704.5u, 702.158b (each creature chooses once and keeps its designation); fix: write no new sector asks while a sector ask is open or answered but not yet applied"]
fn two_creatures_per_player_are_each_asked_once() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([SPACE_BELEREN, GRIZZLY_BEARS, GRIZZLY_BEARS]),
        P2.battlefield([GIANT_SPIDER, GIANT_SPIDER]),
    ]);

    game.pass_priority()?;
    let mut questions = 0usize;
    while let Some(choice) = game.pending_choice() {
        questions += 1;
        if questions > 8 {
            break;
        }
        let who = if choice.player() == p1.id { p1 } else { p2 };
        game.play([TestPlayerActions::of(who).choose_number(1)])?;
    }

    assert_eq!(
        questions, 4,
        "704.5u: each player chooses one sector designation for each creature they control"
    );
    Ok(())
}

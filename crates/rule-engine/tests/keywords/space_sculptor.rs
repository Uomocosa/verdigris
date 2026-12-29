use crate::testing::*;

#[test]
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

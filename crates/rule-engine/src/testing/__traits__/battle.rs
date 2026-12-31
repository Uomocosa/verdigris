use crate::testing;
use crate::turns;

pub trait Battle {
    fn new(players: [testing::PlayerSetup; 2]) -> (Self, [testing::TestPlayer; 2])
    where
        Self: Sized;

    fn new_on_turn(
        turn_number: u32,
        step: turns::Step,
        players: [testing::PlayerSetup; 2],
    ) -> (Self, [testing::TestPlayer; 2])
    where
        Self: Sized;

    fn play(
        &mut self,
        steps: impl IntoIterator<Item = testing::TestPlayerActions>,
    ) -> Result<(), testing::PlayError>;

    fn as_mock_game(&self) -> &testing::MockGame;

    fn as_mock_game_mut(&mut self) -> &mut testing::MockGame;
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::testing::*;
    use crate::turns;

    use crate::testing::traits::battle::Battle;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears]),
        ])?;
        let (mut turned, [_, p2]) = MockGame::new_on_turn(2, turns::Step::Untap, [P1, P2.active()]);
        turned.play([p2.pass_priority()])?;
        Ok(())
    }
}

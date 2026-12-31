use bevy::prelude::{MessageReader, MessageWriter};

use crate::Did;
use crate::GameMutToBeDeleted;
use crate::Resolve;
use crate::events;

/// 500.7. Some effects can give a player extra turns. They do this by adding the turns directly
/// after the specified turn. If a player is given multiple extra turns, the extra turns are added
/// one at a time. If multiple players are given extra turns, the extra turns are added one at
/// a time, in APNAP order (see rule 101.4). The most recently created turn will be taken first.
///
/// # Notes
///
/// 500.7: "If multiple players are given extra turns, the extra turns are added one at a time, in
/// APNAP order (see rule 101.4)." Not implemented: no card in the fixtures gives extra turns to
/// several players at once, so extra turns are queued in the order their effects resolve rather
/// than in APNAP order.
pub fn r500_7_extra_turns(
    mut added: MessageReader<Resolve<events::AddTurn>>,
    mut did_additions: MessageWriter<Did<events::AddTurn>>,
    mut game: GameMutToBeDeleted,
) {
    for add in added.read() {
        game.add_extra_turn(add.player);
        did_additions.write(Did(**add));
    }
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::events;
    use crate::mana;
    use crate::testing::*;

    #[test]
    fn a_player_given_an_extra_turn_takes_it_before_the_next_player() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([TIME_WARP]).mana_pool(mana![3, U, U]), P2]);
        let [time_warp] = game.player(p1).cards_in(HAND).exactly::<1>(TIME_WARP)?;

        game.play([
            p1.cast(time_warp).targeting(p1).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([p1.end_turn(), p2.end_turn()])?;

        assert_eq!(game.turn().active, p1.id);
        assert_eq!(game.turn().number, 2);
        assert!(
            game.did_rows::<events::AddTurn>()
                .iter()
                .any(|row| row.value == frogmyr::Value::Entity((*p1.id).to_bits()))
        );
        game.play([p1.end_turn(), p2.end_turn()])?;
        assert_eq!(game.turn().active, p2.id);
        assert_eq!(game.turn().number, 3);
        Ok(())
    }

    #[test]
    fn two_extra_turns_are_taken_before_the_next_players_turn() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([TIME_WARP, TIME_WARP]).mana_pool(mana![3, U, U, 3, U, U]),
            P2,
        ]);
        let [first, second] = game.player(p1).cards_in(HAND).exactly::<2>(TIME_WARP)?;

        game.play([
            p1.cast(first).targeting(p1).pass_priority(),
            p2.pass_priority(),
            p1.cast(second).targeting(p1).pass_priority(),
            p2.pass_priority(),
        ])?;

        game.play([p1.end_turn(), p2.end_turn()])?;
        assert_eq!(game.turn().active, p1.id);
        assert_eq!(game.turn().number, 2);
        game.play([p1.end_turn(), p2.end_turn()])?;
        assert_eq!(game.turn().active, p1.id);
        assert_eq!(game.turn().number, 3);
        game.play([p1.end_turn(), p2.end_turn()])?;
        assert_eq!(game.turn().active, p2.id);
        assert_eq!(game.turn().number, 4);
        Ok(())
    }
}

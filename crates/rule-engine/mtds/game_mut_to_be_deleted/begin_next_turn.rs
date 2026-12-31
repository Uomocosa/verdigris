use crate::GameMutToBeDeleted;
use crate::players;
use crate::turns;

pub fn begin_next_turn<'w, 's>(
    game: &mut GameMutToBeDeleted<'w, 's>,
) -> Option<players::PlayerView<'w, 's>> {
    let next_id = loop {
        match game.turn_state.extra_turns.pop() {
            Some(player) if game.players.is_still_in_the_game(player) => break player,
            Some(_) => {}
            None => {
                break game.players.view(game.turn_state.turn.active).next_in_turn_order()?.id;
            }
        }
    };
    let number = game.turn_state.turn.number.saturating_add(1);
    let extra_turns = std::mem::take(&mut game.turn_state.extra_turns);
    *game.turn_state = turns::TurnState::from(turns::Turn {
        number,
        active: next_id,
        step: turns::Step::Untap,
    });
    game.turn_state.extra_turns = extra_turns;
    game.turn_state.priority.give_to(next_id);
    Some(game.players.view(next_id))
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::GameMutToBeDeleted;
    use crate::testing::*;
    use crate::turns;

    use super::begin_next_turn;

    #[test]
    fn test_usage() {
        let (mut game, [_p1, p2]) = MockGame::new([P1, P2]);
        game.app
            .world_mut()
            .run_system_once(move |mut answers: GameMutToBeDeleted| {
                let next = begin_next_turn(&mut answers);
                assert_eq!(next.map(|player| player.id), Some(p2.id));
                assert_eq!(answers.step(), turns::Step::Untap);
                assert_eq!(
                    answers.priority_holder().map(|player| player.id),
                    Some(p2.id)
                );
            })
            .unwrap();
    }

    #[test]
    fn the_most_recent_extra_turn_is_taken_first() {
        let (mut game, [p1, p2]) = MockGame::new([P1, P2]);
        game.app
            .world_mut()
            .run_system_once(move |mut answers: GameMutToBeDeleted| {
                answers.add_extra_turn(p1.id);
                answers.add_extra_turn(p2.id);
                let next = begin_next_turn(&mut answers);
                assert_eq!(next.map(|player| player.id), Some(p2.id));
                assert_eq!(answers.turn_state.turn.number, 2);
                let next = begin_next_turn(&mut answers);
                assert_eq!(next.map(|player| player.id), Some(p1.id));
                assert_eq!(answers.turn_state.turn.number, 3);
                let next = begin_next_turn(&mut answers);
                assert_eq!(next.map(|player| player.id), Some(p2.id));
                assert_eq!(answers.turn_state.turn.number, 4);
            })
            .unwrap();
    }
}

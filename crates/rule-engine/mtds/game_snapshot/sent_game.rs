use bevy::prelude::Entity;
use verdigris_plugin::GuestAnswer;

use crate::plugins;

pub fn sent_game<F>(
    snapshot: &plugins::GameSnapshot,
    handle_for: &mut F,
    rule_id: magic_vocabulary::terms::ChoiceId,
) -> magic_engine::Game<'static>
where
    F: FnMut(Entity) -> u32,
{
    let step = snapshot.turn_state.single_inner().ok().map(|state| state.turn.step);
    let mut answers = Vec::new();
    for stored in snapshot.answers() {
        answers.push(GuestAnswer {
            id: stored.id,
            player: handle_for(*stored.player),
            among: stored.among.iter().map(|entity| handle_for(*entity)).collect(),
            chosen: vec![handle_for(stored.chosen)],
        });
    }
    magic_engine::Game {
        step,
        answers,
        rule_id,
        reads: None,
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::plugins;
    use crate::testing::*;

    use super::sent_game;

    #[test]
    fn test_usage() {
        let (mut game, [_p1, _p2]) = MockGame::new([P1, P2]);
        game.app
            .world_mut()
            .run_system_once(|snapshot: plugins::GameSnapshot| {
                let sent = sent_game(
                    &snapshot,
                    &mut |_| 1,
                    magic_vocabulary::terms::ChoiceId("test/sent"),
                );
                assert_eq!(sent.rule_id, magic_vocabulary::terms::ChoiceId("test/sent"));
                assert_eq!(sent.answers.len(), 0);
                assert!(sent.step.is_some());
            })
            .unwrap();
    }
}

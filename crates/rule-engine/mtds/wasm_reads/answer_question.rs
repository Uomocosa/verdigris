use bevy::prelude::Entity;

use crate::plugins;

const MAX_READS: u32 = 100;

pub fn answer_question(
    reads: &mut plugins::WasmReads,
    rule: &str,
    question_bytes: &[u8],
) -> Result<Vec<u8>, String> {
    reads.count = reads.count.saturating_add(1);
    if reads.count > MAX_READS {
        let message = format!(
            "{rule} wasm rule: reading the game over the limit of {MAX_READS} reads per call"
        );
        bevy::log::error!(target: "verdigris::plugin", "{message}");
        return Err(message);
    }
    let question: magic_engine::GameQuestion = postcard::from_bytes(question_bytes)
        .map_err(|error| format!("{rule} wasm rule: cannot decode the read: {error}"))?;
    let snapshot = reads.snapshot;
    let guest = &mut *reads.guest;
    let mut issue = |entity: Entity| guest.handle_for_entity(entity);
    let answer = match question {
        magic_engine::GameQuestion::Players => {
            magic_engine::GameAnswer::Players(snapshot.read_players(&mut issue))
        }
        magic_engine::GameQuestion::All(filter) => {
            let objects = snapshot.read_all(&filter, &mut issue).map_err(|error| {
                let message = format!("{rule} wasm rule: reading the game failed: {error}");
                bevy::log::error!(target: "verdigris::plugin", "{message}");
                message
            })?;
            magic_engine::GameAnswer::All(objects)
        }
        magic_engine::GameQuestion::ActivePlayer => {
            magic_engine::GameAnswer::ActivePlayer(snapshot.read_active_player(&mut issue))
        }
    };
    postcard::to_allocvec(&answer)
        .map_err(|error| format!("{rule} wasm rule: cannot encode the answer: {error}"))
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::plugins::{GameSnapshot, WasmReads, WasmRule};
    use crate::testing::*;

    use super::{MAX_READS, answer_question};

    #[test]
    fn test_usage() {
        let (mut game, [_p1, _p2]) = MockGame::new([P1, P2]);
        game.app
            .world_mut()
            .run_system_once(|snapshot: GameSnapshot| {
                let mut guest = WasmRule::from_wasm_for_rule("704.5a", &[], 10);
                let mut reads = WasmReads {
                    snapshot,
                    guest: &mut guest,
                    count: 0,
                };
                let question = postcard::to_allocvec(&magic_engine::GameQuestion::Players)
                    .expect("the question");
                let bytes = answer_question(&mut reads, "704.5a", &question).expect("answered");
                let answer: magic_engine::GameAnswer =
                    postcard::from_bytes(&bytes).expect("the answer decodes");
                assert!(matches!(
                    answer,
                    magic_engine::GameAnswer::Players(players) if players.len() == 2
                ));
                reads.count = MAX_READS;
                let refused = answer_question(&mut reads, "704.5a", &question).unwrap_err();
                assert!(refused.contains("over the limit"), "{refused}");
            })
            .unwrap();
    }
}

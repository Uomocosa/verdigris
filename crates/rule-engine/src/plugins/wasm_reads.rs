use atomic_delegate_macros::atomic_delegates;

use crate::plugins;

pub struct WasmReads<'w, 's, 'guest> {
    pub snapshot: plugins::GameSnapshot<'w, 's>,
    pub guest: &'guest mut plugins::WasmRule,
    pub count: u32,
}

#[atomic_delegates]
impl WasmReads<'_, '_, '_> {
    pub fn answer_question(
        &mut self,
        rule: &str,
        question_bytes: &[u8],
    ) -> Result<Vec<u8>, String> {
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::plugins;
    use crate::testing::*;

    #[test]
    fn test_usage() {
        let (mut game, [_p1, _p2]) = MockGame::new([P1, P2]);
        game.app
            .world_mut()
            .run_system_once(|snapshot: plugins::GameSnapshot<'_, '_>| {
                let mut guest = plugins::WasmRule::from_wasm_for_rule("704.5a", &[], 10);
                let mut reads = plugins::WasmReads {
                    snapshot,
                    guest: &mut guest,
                    count: 0,
                };
                let question = postcard::to_allocvec(&magic_engine::GameQuestion::Players)
                    .expect("the question");
                let bytes =
                    reads.answer_question("704.5a", &question).expect("the players are answered");
                let answer: magic_engine::GameAnswer =
                    postcard::from_bytes(&bytes).expect("the answer decodes");
                let magic_engine::GameAnswer::Players(players) = answer else {
                    panic!("the players answer");
                };
                assert_eq!(players.len(), 2);
                assert_eq!(reads.count, 1);
            })
            .unwrap();
    }
}

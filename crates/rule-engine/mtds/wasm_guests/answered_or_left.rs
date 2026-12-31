use crate::plugins;

pub fn answered_or_left(
    waiting: &[plugins::PendingQuestion],
    snapshot: &plugins::GameSnapshot,
) -> bool {
    let answers = snapshot.answers();
    waiting.iter().any(|question| {
        !snapshot.players.is_still_in_the_game(question.player)
            || answers.iter().any(|answer| {
                answer.id == question.id
                    && *question.player == *answer.player
                    && answer.among.len() == question.among.len()
                    && question.among.iter().all(|entity| answer.among.contains(entity))
            })
    })
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Entity;

    use crate::HAND;
    use crate::StoredAnswer;
    use crate::plugins::{GameSnapshot, PendingQuestion};
    use crate::testing::*;

    use super::answered_or_left;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.hand([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let question = PendingQuestion {
            id: magic_vocabulary::terms::ChoiceId("test/choice"),
            player: p1.id,
            count: 1,
            among: vec![*bears],
        };
        game.app
            .world_mut()
            .run_system_once(move |snapshot: GameSnapshot| {
                assert!(!answered_or_left(
                    std::slice::from_ref(&question),
                    &snapshot
                ));
                let store = snapshot.answers.single_inner().expect("the answer store");
                store.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(
                    StoredAnswer {
                        id: magic_vocabulary::terms::ChoiceId("test/choice"),
                        player: p1.id,
                        among: vec![*bears],
                        chosen: *bears,
                    },
                );
                assert!(answered_or_left(std::slice::from_ref(&question), &snapshot));
            })
            .unwrap();
        let _ = Entity::PLACEHOLDER;
        let _ = p2;
        Ok(())
    }
}

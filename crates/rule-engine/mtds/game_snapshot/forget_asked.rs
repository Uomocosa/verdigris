use crate::plugins;

pub fn forget_asked(snapshot: &plugins::GameSnapshot, asked: &[plugins::PendingQuestion]) {
    if asked.is_empty() {
        return;
    }
    let Ok(store) = snapshot.answers.single_inner() else {
        return;
    };
    let mut inner = store.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let asked_among: Vec<Vec<bevy::prelude::Entity>> =
        asked.iter().map(|question| question.among.clone()).collect();
    inner.retain(|stored| {
        !asked.iter().zip(&asked_among).any(|(question, among)| {
            question.id == stored.id
                && *question.player == *stored.player
                && among.len() == stored.among.len()
                && among.iter().all(|entity| stored.among.contains(entity))
        })
    });
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Entity;

    use crate::BATTLEFIELD;
    use crate::StoredAnswer;
    use crate::plugins::{GameSnapshot, PendingQuestion};
    use crate::testing::*;

    use super::forget_asked;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([ISAMARU_HOUND_OF_KONDA, ISAMARU_HOUND_OF_KONDA]),
            P2,
        ]);
        let [first, second] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(ISAMARU_HOUND_OF_KONDA)?;
        game.play([p1.pass_priority()])?;
        game.app
            .world_mut()
            .run_system_once(move |snapshot: GameSnapshot| {
                {
                    let store = snapshot.answers.single_inner().expect("the answer store");
                    store.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(
                        StoredAnswer {
                            id: magic_vocabulary::terms::ChoiceId("test/choice"),
                            player: p1.id,
                            among: vec![*first, *second],
                            chosen: *first,
                        },
                    );
                }
                assert_eq!(snapshot.answers().len(), 1);
                forget_asked(
                    &snapshot,
                    &[PendingQuestion {
                        id: magic_vocabulary::terms::ChoiceId("test/choice"),
                        player: magic_vocabulary::terms::PlayerId(*p1.id),
                        count: 1,
                        among: vec![*second, *first],
                    }],
                );
                assert_eq!(snapshot.answers().len(), 0);
                let _ = Entity::PLACEHOLDER;
            })
            .unwrap();
        Ok(())
    }
}

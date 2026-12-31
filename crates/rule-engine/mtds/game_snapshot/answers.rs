use crate::StoredAnswer;
use crate::plugins;

pub fn answers(snapshot: &plugins::GameSnapshot) -> Vec<StoredAnswer> {
    let Ok(store) = snapshot.answers.single_inner() else {
        return Vec::new();
    };
    let inner = store.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    inner
        .iter()
        .map(|stored| StoredAnswer {
            id: stored.id,
            player: stored.player,
            among: stored.among.clone(),
            chosen: stored.chosen,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::plugins::GameSnapshot;
    use crate::testing::*;

    use super::answers;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1, P2]);
        game.play([p1.pass_priority()])?;
        game.app
            .world_mut()
            .run_system_once(|snapshot: GameSnapshot| {
                assert_eq!(answers(&snapshot).len(), 0);
            })
            .unwrap();
        Ok(())
    }
}

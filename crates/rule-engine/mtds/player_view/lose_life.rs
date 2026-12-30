use crate::players;
use magic_vocabulary::logic::{Action, Outcome};

pub fn lose_life(view: &players::PlayerView, amount: u32) -> Outcome {
    Outcome {
        actions: vec![Action::LoseLife {
            player: view.id,
            amount,
        }],
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::players;
    use crate::testing::*;
    use magic_vocabulary::logic::Action;

    use super::lose_life;

    #[test]
    fn test_usage() {
        let (mut game, [p1, ..]) = MockGame::new([P1, P2]);
        game.app
            .world_mut()
            .run_system_once(move |all: players::Players| {
                assert_eq!(
                    lose_life(&all.view(p1.id), 1).actions,
                    vec![Action::LoseLife {
                        player: p1.id,
                        amount: 1
                    }]
                );
            })
            .unwrap();
    }
}

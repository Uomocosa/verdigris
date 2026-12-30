use crate::players;
use crate::sdk;

pub fn lose_the_game(view: &players::PlayerView) -> sdk::Outcome {
    sdk::Outcome {
        actions: vec![sdk::Action::LoseGame { player: view.id }],
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::players;
    use crate::sdk::Action;
    use crate::testing::*;

    use super::lose_the_game;

    #[test]
    fn test_usage() {
        let (mut game, [p1, ..]) = MockGame::new([P1, P2]);
        game.app
            .world_mut()
            .run_system_once(move |all: players::Players| {
                assert_eq!(
                    lose_the_game(&all.view(p1.id)).actions,
                    vec![Action::LoseGame { player: p1.id }]
                );
            })
            .unwrap();
    }
}

use bevy::prelude::Entity;

use crate::Game;
use crate::players;

pub fn name_and_controller(game: &Game, entity: Entity) -> Option<(String, players::PlayerId)> {
    let (_, controller, definition, _, face_down) = game.permanents.get(entity).ok()?;
    if face_down.is_some() {
        return None;
    }
    let name = definition.name.as_str().to_owned();
    if name.is_empty() {
        return None;
    }
    Some((name, **controller))
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Entity;

    use crate::BATTLEFIELD;
    use crate::Game;
    use crate::testing::*;

    use super::name_and_controller;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([P1.battlefield([ISAMARU_HOUND_OF_KONDA]), P2]);
        let [isamaru] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ISAMARU_HOUND_OF_KONDA)?;
        let entity: Entity = *isamaru;
        game.app.update();
        game.app
            .world_mut()
            .run_system_once(move |game: Game| {
                assert_eq!(
                    name_and_controller(&game, entity),
                    Some((String::from("Isamaru, Hound of Konda"), p1.id))
                );
            })
            .unwrap();
        Ok(())
    }
}

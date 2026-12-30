use bevy::prelude::Entity;

use crate::Game;

pub trait SameName {
    #[must_use]
    fn with_the_same_name_and_controller(self, game: &Game) -> Vec<Vec<Entity>>;
}

impl SameName for Vec<Entity> {
    fn with_the_same_name_and_controller(self, game: &Game) -> Vec<Vec<Entity>> {
        let mut groups: Vec<Self> = Vec::new();
        for entity in self {
            let Some((name, controller)) = game.name_and_controller(entity) else {
                continue;
            };
            if let Some(group) = groups.iter_mut().find(|group| {
                group.first().is_some_and(|first| {
                    game.name_and_controller(*first).is_some_and(
                        |(other_name, other_controller)| {
                            other_name == name && other_controller == controller
                        },
                    )
                })
            }) {
                group.push(entity);
            } else {
                groups.push(vec![entity]);
            }
        }
        groups.into_iter().filter(|group| group.len() >= 2).collect()
    }
}

#[cfg(test)]
mod tests {
    use crate::Game;
    use crate::testing::*;
    use bevy::ecs::system::RunSystemOnce;

    use super::SameName;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, ..]) =
            MockGame::new([P1.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS, FOREST]), P2]);
        game.play([p1.pass_priority()])?;
        game.app
            .world_mut()
            .run_system_once(move |game: Game| {
                let all = game.all(vocabulary::card_text::permanent());
                assert_eq!(all.len(), 3);
                let sizes: Vec<usize> =
                    all.with_the_same_name_and_controller(&game).iter().map(Vec::len).collect();
                assert_eq!(sizes, vec![2]);
            })
            .unwrap();
        Ok(())
    }
}

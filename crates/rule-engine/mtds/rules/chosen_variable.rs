use bevy::prelude::Entity;
use magic_vocabulary::terms;

use crate::rules;
use crate::stack;
use crate::zones;

pub fn chosen_variable(
    answers: &rules::Rules,
    variable: terms::VariableName,
    comparison: &rules::Comparison,
    viewpoint: Option<Entity>,
) -> bool {
    let announced = match variable {
        terms::VariableName::X => {
            let value = |entity: Entity| {
                answers
                    .entities
                    .get(entity)
                    .ok()
                    .and_then(|e| e.get::<stack::ChosenX>().copied())
                    .map(|chosen| *chosen)
            };
            viewpoint
                .and_then(|subject| {
                    value(subject).or_else(|| {
                        answers
                            .entities
                            .iter()
                            .find(|e| e.get::<zones::LeftZone>().is_some_and(|lz| **lz == subject))
                            .and_then(|e| value(e.id()))
                    })
                })
                .unwrap_or_default()
        }
        terms::VariableName::Y | terms::VariableName::Z => 0,
    };
    let announced = i32::try_from(announced).unwrap_or(i32::MAX);
    comparison.holds(announced)
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use magic_vocabulary::terms;

    use crate::BATTLEFIELD;
    use crate::rules;
    use crate::stack;
    use crate::testing::*;

    use super::chosen_variable;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let bears = *bears;
        game.app
            .world_mut()
            .run_system_once(move |mut commands: bevy::prelude::Commands| {
                commands.entity(bears).insert(stack::ChosenX(5));
            })
            .unwrap();
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(chosen_variable(
                    &answers,
                    terms::VariableName::X,
                    &rules::Comparison::OrMore(5),
                    Some(bears)
                ));
                assert!(!chosen_variable(
                    &answers,
                    terms::VariableName::X,
                    &rules::Comparison::OrMore(6),
                    Some(bears)
                ));
                assert!(!chosen_variable(
                    &answers,
                    terms::VariableName::X,
                    &rules::Comparison::OrMore(1),
                    None
                ));
            })
            .unwrap();
        Ok(())
    }
}

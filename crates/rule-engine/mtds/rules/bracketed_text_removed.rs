use bevy::prelude::Entity;
use magic_vocabulary::terms;

use crate::rules;

pub fn bracketed_text_removed(answers: &rules::Rules, source: Entity) -> bool {
    answers.definitions.get(source).is_ok_and(|definition| {
        definition.text_changes().iter().any(|change| {
            change.change == terms::TextChangeKind::RemoveAllInSquareBrackets
                && change.paid_cost().is_some_and(|(id, instance)| {
                    answers.paid_alternative_cost(id, instance, Some(source))
                })
        })
    })
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::rules;
    use crate::testing::*;

    use super::bracketed_text_removed;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(!bracketed_text_removed(&answers, *bears));
            })
            .unwrap();
        Ok(())
    }
}

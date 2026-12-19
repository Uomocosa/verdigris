use vocabulary::terms;

use crate::players;
use crate::rules;

pub fn controls_a_permanent_with(
    view: &players::PlayerView<'_, '_>,
    keyword: terms::KeywordId,
    answers: &rules::Rules,
) -> bool {
    view.players.permanents.iter().any(|(entity, controller, _)| {
        ***controller == *view.id
            && answers
                .characteristics(entity, false)
                .keywords
                .iter()
                .any(|candidate| candidate.id == keyword)
    })
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::keywords;
    use crate::players;
    use crate::rules;
    use crate::testing::*;

    use super::controls_a_permanent_with;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([WIND_DRAKE]), P2]);
        game.play([p1.pass_priority()])?;
        game.app
            .world_mut()
            .run_system_once(move |all: players::Players, answers: rules::Rules| {
                let view = all.view(p1.id);
                assert!(controls_a_permanent_with(
                    &view,
                    keywords::flying().id,
                    &answers
                ));
                assert!(!controls_a_permanent_with(
                    &view,
                    keywords::haste().id,
                    &answers
                ));
            })
            .unwrap();
        Ok(())
    }
}

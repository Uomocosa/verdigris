use magic_vocabulary::terms;

use crate::players;
use crate::rules;

pub fn controls_a_permanent_with(
    view: &players::PlayerView<'_, '_>,
    keyword: terms::KeywordId,
    answers: &rules::Rules,
) -> bool {
    let grants = |modification: &terms::Modification| {
        let gained = |modification: &terms::Modification| {
            matches!(
                modification,
                terms::Modification::Characteristic(terms::Layered::GainKeyword(granted))
                    if granted.id == keyword
            )
        };
        gained(modification)
            || matches!(modification, terms::Modification::Continuous(inner) if gained(&inner.modification))
    };
    let granted_somewhere = answers.effects.iter().any(|effect| grants(&effect.modification))
        || answers.static_sources.iter().any(|(_, definition, _)| {
            definition.continuous_abilities().any(|ability| grants(&ability.modification))
                || definition
                    .keywords()
                    .flat_map(|candidate| candidate.abilities())
                    .any(|modification| grants(&modification))
        });
    bevy::log::trace!(
        target: "verdigris::controls_a_permanent_with",
        player = ?view.id,
        keyword = ?keyword,
        granted_somewhere,
        "permanent-with-keyword check"
    );
    view.players.permanents.iter().any(|(entity, controller, definition)| {
        ***controller == *view.id
            && (granted_somewhere || definition.keywords().any(|candidate| candidate.id == keyword))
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

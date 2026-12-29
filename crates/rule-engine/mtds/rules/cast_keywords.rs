use bevy::prelude::Entity;

use crate::rules;

pub fn cast_keywords(answers: &rules::Rules, spell: Entity) -> Vec<vocabulary::logic::Keyword> {
    let Ok(definition) = answers.definitions.get(spell) else {
        return Vec::new();
    };
    let has_effect = answers.effects.iter().any(|effect| effect.affected == spell);
    let mut keywords: Vec<vocabulary::logic::Keyword> = if has_effect {
        answers.characteristics(spell, false).keywords
    } else {
        definition.keywords().collect()
    };
    let granted = answers.granted_keywords(spell);
    if has_effect {
        let mut present = keywords.clone();
        for keyword in granted {
            match present.iter().position(|candidate| candidate == &keyword) {
                Some(position) => {
                    present.remove(position);
                }
                None => keywords.push(keyword),
            }
        }
    } else {
        keywords.extend(granted);
    }
    keywords
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::HAND;
    use crate::rules;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::THINK_TWICE;
    use crate::testing::TestResult;

    use super::cast_keywords;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([THINK_TWICE]), P2]);
        let [think_twice] = game.player(p1).cards_in(HAND).exactly::<1>(THINK_TWICE)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let printed: Vec<_> = answers
                    .definitions
                    .get(*think_twice)
                    .map_or_default(|definition| definition.keywords().collect());
                assert_eq!(cast_keywords(&answers, *think_twice), printed);
                assert!(
                    cast_keywords(&answers, *think_twice)
                        .iter()
                        .any(|keyword| keyword.id
                            == vocabulary::terms::KeywordId("702.34a/flashback")),
                    "702.34a: flashback is among the spell's cast keywords"
                );
            })
            .unwrap();
        Ok(())
    }
}

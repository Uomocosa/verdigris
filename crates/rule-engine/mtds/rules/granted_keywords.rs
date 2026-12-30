use bevy::prelude::Entity;
use magic_vocabulary::terms::ZoneName;

use crate::STACK;
use crate::abilities::traits::continuous_applies_ext::ContinuousAppliesExt;
use crate::effects;
use crate::rules;
use crate::zones;

pub fn granted_keywords(
    answers: &rules::Rules,
    spell: Entity,
) -> Vec<magic_vocabulary::logic::Keyword> {
    let on_stack = answers
        .entities
        .get(spell)
        .ok()
        .and_then(|found| found.get::<zones::InZone>())
        .is_some_and(|in_zone| answers.zones.contains(STACK, **in_zone));
    if !on_stack {
        return Vec::new();
    }
    let mut granted = Vec::new();
    for (source, _definition, in_zone) in answers.static_sources.iter() {
        for ability in answers.continuous_abilities(source) {
            if !answers.functions_in_zone(&ability, **in_zone, &[ZoneName::Battlefield]) {
                continue;
            }
            if !ability.applies(answers, source, spell) {
                continue;
            }
            match &ability.modification {
                effects::Modification::Characteristic(effects::Layered::GainKeyword(keyword)) => {
                    granted.push(keyword.clone());
                }
                effects::Modification::Characteristic(effects::Layered::GainAbilities(
                    abilities,
                )) => {
                    for ability in abilities {
                        if let magic_vocabulary::logic::Ability::Static(
                            magic_vocabulary::terms::StaticAbility::Keyword(keyword),
                        ) = ability
                        {
                            granted.push(keyword.clone());
                        }
                    }
                }
                _ => {}
            }
        }
    }
    granted
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::HAND;
    use crate::mana;
    use crate::rules;
    use crate::testing::COLOSSAL_DREADMAW;
    use crate::testing::HUNTING_VELOCIRAPTOR;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;

    use super::granted_keywords;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([HUNTING_VELOCIRAPTOR])
                .hand([COLOSSAL_DREADMAW])
                .mana_pool(mana![4, G, G]),
            P2,
        ]);
        let [dreadmaw] = game.player(p1).cards_in(HAND).exactly::<1>(COLOSSAL_DREADMAW)?;
        game.play([p1.cast(dreadmaw)])?;
        let [spell] = game.stack().exactly::<1>(COLOSSAL_DREADMAW)?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let granted = granted_keywords(&answers, *spell);
                assert!(
                    granted
                        .iter()
                        .any(|keyword| keyword.id
                            == magic_vocabulary::terms::KeywordId("702.76a/prowl")),
                    "Hunting Velociraptor grants prowl to the dinosaur spell: {granted:?}"
                );
            })
            .unwrap();
        Ok(())
    }
}

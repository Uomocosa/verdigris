use bevy::prelude::Entity;

use crate::abilities;
use crate::effects;
use crate::rules;

pub fn mods_with_statics(
    answers: &rules::Rules,
    entity: Entity,
    functioning: &[rules::FunctioningStaticChange],
) -> Vec<effects::Modification> {
    let characteristics = answers.characteristics(entity, true);
    let replacements: Vec<effects::Modification> = characteristics
        .replacement_abilities
        .iter()
        .map(|replacement| {
            let abilities::Replacement::Rule(change) = replacement;
            effects::Modification::Rule(change.as_ref().clone())
        })
        .collect();
    let mut modifications: Vec<effects::Modification> = Vec::new();
    for (keyword, current) in
        magic_vocabulary::logic::Keyword::instances_in_order(characteristics.keywords)
    {
        modifications.extend(keyword.abilities_with_instance(current));
    }
    modifications.extend(replacements);
    modifications.extend(
        answers.static_changes(entity, functioning).into_iter().map(effects::Modification::Rule),
    );
    let mut ordered: Vec<effects::ContinuousEffect> =
        answers.effects.iter().filter(|effect| effect.affected == entity).cloned().collect();
    ordered.sort_by_key(|effect| effect.timestamp);
    modifications.extend(ordered.into_iter().map(|effect| effect.modification));
    modifications
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::effects;
    use crate::events;
    use crate::keywords;
    use crate::rules;
    use crate::testing::*;

    use super::mods_with_statics;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([TEST_RULE_WAIVER]), P2]);
        let [waiver] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_RULE_WAIVER)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let modifications =
                    mods_with_statics(&answers, *waiver, &answers.functioning_static_changes());
                assert_eq!(
                    modifications,
                    [
                        effects::Modification::Rule(rules::RuleChange {
                            target: rules::Target::Restriction(UNTAPPED),
                            change: rules::Change::AsThough {
                                holder: TestRule::ATTACKER.into(),
                            },
                        }),
                        effects::Modification::Rule(rules::RuleChange {
                            target: rules::Target::event::<TestRule>(),
                            change: rules::Change::Must,
                        }),
                        effects::Modification::Rule(rules::RuleChange {
                            target: rules::Target::event::<TestStep>(),
                            change: rules::Change::Skip {
                                when: rules::Condition::True,
                            },
                        }),
                    ]
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn reach_waives_flying_blockers_for_itself() -> TestResult {
        let (mut game, [_, p2]) = MockGame::new([P1, P2.battlefield([GIANT_SPIDER])]);
        let [spider] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GIANT_SPIDER)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(
                    mods_with_statics(&answers, *spider, &answers.functioning_static_changes())
                        .contains(&effects::Modification::Rule(rules::RuleChange {
                            target: rules::Target::Restriction(keywords::flying::BLOCKERS),
                            change: rules::Change::AsThough {
                                holder: events::DeclareBlocker::BLOCKER.into(),
                            },
                        }))
                );
            })
            .unwrap();
        Ok(())
    }
}

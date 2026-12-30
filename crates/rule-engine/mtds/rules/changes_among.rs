use bevy::prelude::Entity;
use magic_vocabulary::terms::OriginZone;

use crate::effects;
use crate::events;
use crate::rules;
use crate::stack;

pub fn changes_among(
    answers: &rules::Rules,
    entity: Entity,
    modifications: &[effects::Modification],
    target: rules::Target,
) -> Vec<rules::Change> {
    modifications
        .iter()
        .filter_map(|modification| {
            let effects::Modification::Rule(change) = modification else {
                return None;
            };
            if !change.target.covers(&target) {
                return None;
            }
            if let rules::Target::CostPattern(pattern) = &change.target
                && target == rules::Target::event::<events::Cast>()
                && let Some(origin) = &pattern.from
            {
                let cast_from = answers
                    .entities
                    .get(entity)
                    .ok()
                    .and_then(|found| found.get::<stack::CastFromZone>())
                    .map(|zone| **zone);
                let from_origin = cast_from.is_some_and(|zone| match origin {
                    OriginZone::In(name) => answers.zones.contains(*name, zone),
                    OriginZone::NotIn(name) => !answers.zones.contains(*name, zone),
                });
                if !from_origin {
                    return None;
                }
            }
            Some(change.change.clone())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Entity;

    use crate::BATTLEFIELD;
    use crate::rules;
    use crate::testing::*;

    use super::changes_among;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([TEST_RULE_WAIVER]), P2]);
        let [waiver] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_RULE_WAIVER)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let modifications = answers.mods(*waiver);
                assert_eq!(
                    changes_among(
                        &answers,
                        *waiver,
                        &modifications,
                        rules::Target::Restriction(UNTAPPED)
                    ),
                    vec![rules::Change::AsThough {
                        holder: TestRule::ATTACKER.into()
                    }]
                );
                assert_eq!(
                    changes_among(
                        &answers,
                        *waiver,
                        &modifications,
                        rules::Target::event::<TestStep>()
                    ),
                    vec![rules::Change::Skip {
                        when: rules::Condition::True,
                    }]
                );
                assert_eq!(
                    changes_among(
                        &answers,
                        *waiver,
                        &modifications,
                        rules::Target::event::<TestRule>()
                    ),
                    vec![rules::Change::Must]
                );
                assert_eq!(
                    changes_among(
                        &answers,
                        Entity::from(p1),
                        &answers.mods(Entity::from(p1)),
                        rules::Target::Restriction(UNTAPPED)
                    ),
                    Vec::new()
                );
            })
            .unwrap();
        Ok(())
    }
}

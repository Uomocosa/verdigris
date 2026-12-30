use bevy::prelude::Entity;

use crate::abilities::traits::continuous_applies_ext::ContinuousAppliesExt;
use crate::effects;
use crate::rules;
use magic_vocabulary::terms;

pub fn replacement_source(
    answers: &rules::Rules,
    used: &[(Entity, rules::Change)],
    change: &rules::Change,
    target: rules::Target,
    affected: Entity,
) -> Option<Entity> {
    let count_used = |source: Entity| {
        used.iter()
            .filter(|(used_source, used_change)| *used_source == source && used_change == change)
            .count()
    };
    let found = answers.static_sources.iter().find_map(|(source, _definition, in_zone)| {
        let matching = answers
            .continuous_abilities(source)
            .iter()
            .filter(|ability| {
                matches!(&ability.modification,
                    effects::Modification::Rule(candidate)
                        if candidate.change == *change && candidate.target.covers(&target))
                    && answers.functions_in_zone(
                        ability,
                        **in_zone,
                        &[terms::ZoneName::Battlefield, terms::ZoneName::Stack],
                    )
                    && ability.applies(answers, source, affected)
            })
            .count();
        (matching > count_used(source)).then_some(source)
    });
    found.or_else(|| {
        let source = answers
            .effects
            .iter()
            .find(|effect| {
                effect.affected == affected
                    && effect.modification
                        == effects::Modification::Rule(rules::RuleChange {
                            target,
                            change: change.clone(),
                        })
            })
            .map_or(affected, |effect| effect.source.unwrap_or(affected));
        let allowed = if source == affected {
            answers.changes(affected, target).iter().filter(|held| *held == change).count().max(1)
        } else {
            1
        };
        (count_used(source) < allowed).then_some(source)
    })
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::events;
    use crate::rules;
    use crate::testing::*;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1, P2]);
        game.pass_priority()?;
        let affected = *p1.id;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let change = rules::Change::Must;
                let target = rules::Target::event::<events::MoveToZone>();
                assert_eq!(
                    answers.replacement_source(&[], &change, target, affected),
                    Some(affected),
                    "no static source or effect: the affected object applies its own change"
                );
                assert_eq!(
                    answers.replacement_source(
                        &[(affected, change.clone())],
                        &change,
                        target,
                        affected
                    ),
                    None,
                    "already used once, and no second instance: it applies no more"
                );
            })
            .unwrap();
        Ok(())
    }
}

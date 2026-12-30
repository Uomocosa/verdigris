use crate::effects;
use crate::rules;
use magic_vocabulary::terms;

pub fn functioning_static_changes(answers: &rules::Rules) -> Vec<rules::FunctioningStaticChange> {
    let mut functioning: Vec<rules::FunctioningStaticChange> = Vec::new();
    for (source, _definition, in_zone) in answers.static_sources.iter() {
        let timestamp = answers
            .entities
            .get(source)
            .ok()
            .and_then(|found| found.get::<effects::SourceTimestamp>().map(|stamp| **stamp))
            .unwrap_or(u64::MAX);
        for ability in answers.continuous_abilities(source) {
            let effects::Modification::Rule(change) = &ability.modification else {
                continue;
            };
            let source_is_instant_or_sorcery_spell = answers.is_on_stack(source)
                && answers.characteristics(source, false).types.iter().any(|card_type| {
                    matches!(
                        card_type,
                        terms::CardType::Instant | terms::CardType::Sorcery
                    )
                });
            let zones_this_change_functions_from: &[terms::ZoneName] =
                if source_is_instant_or_sorcery_spell
                    && matches!(
                        &change.change,
                        rules::Change::Instead { .. }
                            | rules::Change::Modify { .. }
                            | rules::Change::Prevent { .. }
                    )
                {
                    &[terms::ZoneName::Battlefield, terms::ZoneName::Stack]
                } else {
                    &[terms::ZoneName::Battlefield]
                };
            if answers.functions_in_zone(&ability, **in_zone, zones_this_change_functions_from) {
                functioning.push(rules::FunctioningStaticChange {
                    source,
                    timestamp,
                    ability,
                });
            }
        }
    }
    functioning.sort_by_key(|found| found.timestamp);
    functioning
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::rules;
    use crate::testing::*;

    use super::functioning_static_changes;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [_, p2]) = MockGame::new([
            P1.hand([LEYLINE_OF_THE_VOID]),
            P2.battlefield([LEYLINE_OF_THE_VOID]),
        ]);
        let [leyline] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(LEYLINE_OF_THE_VOID)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let sources: Vec<_> =
                    functioning_static_changes(&answers).iter().map(|found| found.source).collect();
                assert_eq!(
                    sources,
                    vec![*leyline],
                    "only the one on the battlefield functions"
                );
            })
            .unwrap();
        Ok(())
    }
}

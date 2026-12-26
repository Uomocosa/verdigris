use crate::events;
use crate::rules;
use vocabulary::logic::event::Event;

pub fn holder_changes<E: Event>(
    answers: &rules::Rules,
    event: &E,
    target: rules::Target,
) -> Vec<rules::Change> {
    let mut kept = Vec::new();
    for (reference, entity) in answers.consulted_entities(event) {
        for change in answers.changes(entity, target) {
            if target == rules::Target::event::<events::Cast>()
                && matches!(change, rules::Change::Restrict { .. })
                && reference == events::Cast::SPELL.into()
                && answers
                    .definitions
                    .get(entity)
                    .is_ok_and(vocabulary::logic::CardDefinition::is_split)
            {
                continue;
            }
            let held = match &change {
                rules::Change::Restrict { holder, .. }
                | rules::Change::AsThough { holder }
                | rules::Change::Allow { holder, .. }
                | rules::Change::Instead { holder, .. }
                | rules::Change::Modify { holder, .. }
                | rules::Change::Prevent { holder, .. }
                | rules::Change::Hook { holder, .. } => *holder == reference,
                _ => false,
            };
            if held {
                kept.push(change);
            }
        }
    }
    kept
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::rules;
    use crate::testing::*;

    use super::holder_changes;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) =
            MockGame::new([P1.battlefield([TEST_RULE_WAIVER, GRIZZLY_BEARS]), P2]);
        let [waiver] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_RULE_WAIVER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let waived_event = TestRule {
                    attacker: *waiver,
                    player: p1.id,
                };
                let plain_event = TestRule {
                    attacker: *bears,
                    player: p1.id,
                };
                assert_eq!(
                    holder_changes(
                        &answers,
                        &waived_event,
                        rules::Target::Restriction(UNTAPPED)
                    ),
                    vec![rules::Change::AsThough {
                        holder: TestRule::ATTACKER.into(),
                    }]
                );
                assert_eq!(
                    holder_changes(&answers, &plain_event, rules::Target::Restriction(UNTAPPED)),
                    Vec::new()
                );
            })
            .unwrap();
        Ok(())
    }
}

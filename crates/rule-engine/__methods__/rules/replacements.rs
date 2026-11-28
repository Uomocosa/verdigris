use crate::rules;
use crate::rules::traits::event::Event;

pub fn replacements<E: Event>(
    answers: &rules::Rules,
    event: &E,
) -> Vec<(rules::RuleChange, rules::Then)> {
    let target = rules::Target::event::<E>();
    answers
        .holder_changes(event, target)
        .into_iter()
        .filter_map(|change| {
            let rules::Change::Instead { when, then, .. } = &change else {
                return None;
            };
            if !answers.eval(&when.bind(event), event, None) {
                return None;
            }
            let then = then.clone();
            Some((rules::RuleChange { target, change }, then))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::events;
    use crate::rules;
    use crate::testing::*;

    use super::replacements;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([LABORATORY_MANIAC]), P2]);
        let player = p1.id;
        game.pass_priority();
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let changes: Vec<_> =
                    replacements(&answers, &events::DrawFromEmptyLibrary { player })
                        .into_iter()
                        .map(|(_, then)| then)
                        .collect();
                assert_eq!(
                    changes,
                    vec![rules::Then::Events(vec![rules::EventTemplate::WinGame {
                        who: rules::YOU,
                    }])]
                );
                assert_eq!(
                    replacements(&answers, &events::LoseGame { player }),
                    Vec::new()
                );
            })
            .unwrap();
    }

    #[test]
    fn every_applicable_instead_is_returned() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([
            P1.battlefield_owned_by(&P2, [GRIZZLY_BEARS]).battlefield([LEYLINE_OF_THE_VOID]),
            P2.battlefield([TEST_KALITAS]),
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority();
        let buried = events::PutIntoGraveyard {
            object: *bears,
            cause: rules::EventId("701.8a/destroy"),
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let options = replacements(&answers, &buried);
                assert_eq!(options.len(), 2);
                let (first_change, first_then) = &options[0];
                assert_eq!(
                    first_change.target,
                    rules::Target::event::<events::PutIntoGraveyard>()
                );
                assert_eq!(
                    *first_then,
                    rules::Then::Events(vec![rules::EventTemplate::Exile {
                        what: events::PutIntoGraveyard::OBJECT.into(),
                    }])
                );
            })
            .unwrap();
        Ok(())
    }
}

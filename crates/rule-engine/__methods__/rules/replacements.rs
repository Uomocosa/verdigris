use crate::rules;
use crate::rules::traits::event::Event;

pub fn replacements<E: Event>(answers: &rules::Rules, event: &E) -> Vec<rules::Then> {
    answers
        .holder_changes(event, rules::Target::event::<E>())
        .into_iter()
        .filter_map(|change| match change {
            rules::Change::Instead { when, then, .. } => {
                answers.eval(&when.bind(event), event, None).then_some(then)
            }
            _ => None,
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
                assert_eq!(
                    replacements(&answers, &events::DrawFromEmptyLibrary { player }),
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
                assert_eq!(
                    options[0],
                    rules::Then::Events(vec![rules::EventTemplate::Exile {
                        what: events::PutIntoGraveyard::OBJECT.into(),
                    }])
                );
            })
            .unwrap();
        Ok(())
    }
}

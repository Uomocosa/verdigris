use frogmyr::Value;
use magic_vocabulary::logic::event::Event;

use crate::datalog;
use crate::rules;

pub fn event_reasons<E: Event>(
    answers: &rules::Rules,
    derived: &frogmyr::Facts,
    candidate: u64,
    source: u64,
    event: &E,
) -> Vec<rules::Why> {
    let modifications = rules::ModificationsCache::new(answers);
    let mut reasons = Vec::new();
    for change in
        datalog::Solver::holder_changes(answers, &modifications, event, rules::Target::event::<E>())
    {
        if let rules::Change::Restrict { restriction, .. } = change
            && derived.contains(
                &datalog::VIOLATES,
                &[
                    Value::Sym(*E::ID),
                    Value::Entity(candidate),
                    Value::Entity(source),
                    Value::Sym(restriction.id.card),
                ],
            )
        {
            reasons.push(rules::Why::Restriction(restriction.id));
        }
    }
    if !answers.performs_with_modifications(event, &modifications) {
        reasons.push(rules::Why::NotPerformable);
    }
    reasons
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::actions;
    use crate::datalog;
    use crate::effects;
    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::logic::event::Event;

    use super::event_reasons;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.app.update();
        game.read_rules(|answers, _| {
            let derived = datalog::Solver::build_pick_program(
                &answers.rules,
                &actions::PickChoice {
                    id: actions::ChoiceId("may"),
                    player: p1.id,
                    source: None,
                    among: actions::Candidates::Matching {
                        filter: effects::creature(),
                        context: events::AbilityContext {
                            spell_or_ability: *bears,
                        },
                        check: actions::CandidateCheck::Discard {
                            cause: events::Discard::ID,
                            spell: *bears,
                        },
                    },
                    count: actions::Count::up_to(2),
                    ordered: false,
                },
            )
            .unwrap()
            .evaluate(&datalog::Solver::project_facts(answers, p1.id))
            .unwrap();
            let event = events::Discard {
                cards: vec![*bears],
                cause: events::Discard::ID,
            };
            assert_eq!(
                event_reasons(
                    &answers.rules,
                    &derived,
                    bears.to_bits(),
                    bears.to_bits(),
                    &event
                ),
                Vec::<rules::Why>::new()
            );
        })
        .unwrap();
        Ok(())
    }
}

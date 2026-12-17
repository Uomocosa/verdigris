#[cfg(test)]
use crate::datalog;
#[cfg(test)]
use crate::datalog::traits::datalog_event::DatalogEvent;
#[cfg(test)]
use crate::datalog::translate_restrictions::translate_restrictions;
#[cfg(test)]
use crate::players;
#[cfg(test)]
use crate::rules;
#[cfg(test)]
use frogmyr::Rel;
#[cfg(test)]
use frogmyr::Value;

#[cfg(test)]
pub fn assert_new_translation_matches_old<E: DatalogEvent>(
    answers: &datalog::Answers,
    event: &E,
    viewer: players::PlayerId,
    expected_violates: usize,
) -> Vec<(Rel, Vec<Value>)> {
    let candidate = datalog::Solver::candidate_for::<E>()[0].head.clone();
    let (card, holder) = (E::X.arg, E::Y.arg);
    let mut translated = Vec::new();
    let mut next_hold = 0;
    assert!(
        datalog::Solver::registry_rules(
            &answers.rules,
            event,
            &candidate,
            &card,
            &holder,
            &mut translated,
            &mut next_hold,
        )
        .unwrap()
    );
    let new_rules = translate_restrictions(&rules::Rules::base_restrictions::<E>(), *E::ID);
    assert_eq!(
        new_rules.iter().filter(|rule| *rule.head.rel == "violates").count(),
        expected_violates,
        "one translated violates rule per restriction"
    );
    assert_eq!(
        datalog::Solver::compare_rule_sets(answers, event, viewer, translated, new_rules),
        Ok(()),
        "the new translation must agree with the production translator"
    );
    assert_translation_matches_verdicts(answers, event, viewer)
}

#[cfg(test)]
pub fn assert_old_translation_matches_new<E: DatalogEvent>(
    answers: &datalog::Answers,
    event: &E,
    viewer: players::PlayerId,
    card: rules::ArgRef,
    holder: rules::ArgRef,
    expected_violates: usize,
) -> Vec<(Rel, Vec<Value>)> {
    let candidate_rules = datalog::Solver::candidate_for::<E>();
    let candidate = candidate_rules[0].head.clone();
    let mut old_rules = Vec::new();
    let mut next_hold = 0;
    for restriction in rules::Rules::base_restrictions::<E>() {
        let mut scratch = Vec::new();
        let root = datalog::Solver::translate_holds(
            &restriction.condition.bind(event),
            &card,
            &holder,
            datalog::Solver::X_VAR,
            &candidate,
            &mut scratch,
            &mut next_hold,
        )
        .unwrap();
        old_rules.append(&mut scratch);
        let mut body = vec![
            frogmyr::Literal::Pos(candidate.clone()),
            frogmyr::Literal::Neg(root),
        ];
        if !restriction.unwaivable {
            body.push(frogmyr::Literal::Neg(frogmyr::Atom {
                rel: datalog::Solver::WAIVED,
                terms: vec![
                    frogmyr::Term::Val(Value::Sym(*E::ID)),
                    frogmyr::Term::Var(datalog::Solver::X_VAR),
                    frogmyr::Term::Var(datalog::Solver::Y_VAR),
                    frogmyr::Term::Val(Value::Sym(restriction.id.card)),
                ],
            }));
        }
        old_rules.push(frogmyr::Rule {
            head: frogmyr::Atom {
                rel: datalog::Solver::VIOLATES,
                terms: vec![
                    frogmyr::Term::Val(Value::Sym(*E::ID)),
                    frogmyr::Term::Var(datalog::Solver::X_VAR),
                    frogmyr::Term::Var(datalog::Solver::Y_VAR),
                    frogmyr::Term::Val(Value::Sym(restriction.id.card)),
                ],
            },
            body,
        });
    }
    let new_rules = translate_restrictions(&rules::Rules::base_restrictions::<E>(), *E::ID);
    assert_eq!(
        new_rules.iter().filter(|rule| *rule.head.rel == "violates").count(),
        expected_violates,
        "one translated violates rule per restriction"
    );
    assert_eq!(
        datalog::Solver::compare_rule_sets(answers, event, viewer, old_rules, new_rules.clone(),),
        Ok(()),
        "the new translation must agree with the production translator"
    );
    let facts = datalog::Solver::project_facts(answers, viewer);
    let mut program_rules = candidate_rules;
    program_rules.extend(new_rules);
    frogmyr::Program {
        rules: program_rules,
    }
    .canonical()
    .evaluate(&facts)
    .unwrap()
    .iter()
    .filter(|(rel, _)| *rel == datalog::Solver::VIOLATES || *rel == datalog::Solver::WAIVED)
    .map(|(rel, tuple)| (rel, tuple.to_vec()))
    .collect()
}

#[cfg(test)]
fn assert_translation_matches_verdicts<E: DatalogEvent>(
    answers: &datalog::Answers,
    event: &E,
    viewer: players::PlayerId,
) -> Vec<(Rel, Vec<Value>)> {
    let program = datalog::Solver::build_program(answers, event).unwrap();
    let derived = program.evaluate(&datalog::Solver::project_facts(answers, viewer)).unwrap();
    derived
        .iter()
        .filter(|(rel, _)| *rel == datalog::Solver::VIOLATES || *rel == datalog::Solver::WAIVED)
        .map(|(rel, tuple)| (rel, tuple.to_vec()))
        .collect()
}

#[cfg(test)]
mod tests {
    use frogmyr::Value;

    use crate::BATTLEFIELD;
    use crate::datalog;
    use crate::events;
    use crate::players;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;
    use vocabulary::logic::event::Event;

    use super::assert_new_translation_matches_old;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield_tapped([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Attack {
                attacker: *bears,
                player: viewer,
            };
            let verdicts = assert_new_translation_matches_old(answers, &event, viewer, 5);
            assert!(
                verdicts.contains(&(
                    datalog::Solver::VIOLATES,
                    vec![
                        Value::Sym(*events::Attack::ID),
                        Value::Entity(bears.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::attack::TAPPED.card),
                    ]
                )),
                "a tapped creature cannot attack"
            );
        })
        .unwrap();
        Ok(())
    }
}

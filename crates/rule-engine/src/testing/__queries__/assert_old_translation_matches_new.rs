#[cfg(test)]
use crate::datalog;
#[cfg(test)]
use crate::datalog::traits::datalog_event::DatalogEvent;
#[cfg(test)]
use crate::players;
#[cfg(test)]
use crate::rules;
#[cfg(test)]
use frogmyr::Rel;
#[cfg(test)]
use frogmyr::Value;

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
    let new_rules = datalog::translate_restrictions::translate_restrictions(
        &rules::Rules::base_restrictions::<E>(),
        *E::ID,
    );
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

// no test_usage necessary

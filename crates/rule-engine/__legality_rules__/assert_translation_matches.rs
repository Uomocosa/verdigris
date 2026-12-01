#[cfg(test)]
use frogmyr::Rel;
#[cfg(test)]
use frogmyr::Value;
#[cfg(test)]
use vocabulary::rules::traits::event::Event;

#[cfg(test)]
use crate::legality;
#[cfg(test)]
use crate::legality::prelude::translate_restrictions;
#[cfg(test)]
use crate::players;
#[cfg(test)]
use crate::rules;

#[cfg(test)]
pub fn assert_new_translation_matches_old<E: Event>(
    answers: &rules::Rules,
    event: &E,
    viewer: players::PlayerId,
    expected_violates: usize,
) -> Vec<(Rel, Vec<Value>)> {
    let candidate = legality::DatalogLegality::candidate_for::<E>();
    let (card, holder) = legality::DatalogLegality::event_refs::<E>().unwrap();
    let mut translated = Vec::new();
    let mut next_hold = 0;
    assert!(
        legality::DatalogLegality::registry_rules(
            answers,
            event,
            &candidate.head,
            &card,
            &holder,
            &mut translated,
            &mut next_hold,
        )
        .unwrap()
    );
    let new_rules =
        translate_restrictions(&legality::DatalogLegality::restrictions_for::<E>(), *E::ID);
    assert_eq!(
        new_rules.iter().filter(|rule| *rule.head.rel == "violates").count(),
        expected_violates,
        "one translated violates rule per restriction"
    );
    assert_eq!(
        legality::DatalogLegality::compare_rule_sets(answers, event, viewer, translated, new_rules),
        Ok(()),
        "the new translation must agree with the production translator"
    );
    assert_translation_matches_verdicts(answers, event, viewer)
}

#[cfg(test)]
pub fn assert_old_translation_matches_new<E: Event>(
    answers: &rules::Rules,
    event: &E,
    viewer: players::PlayerId,
    card: rules::ArgRef,
    holder: rules::ArgRef,
    expected_violates: usize,
) -> Vec<(Rel, Vec<Value>)> {
    let candidate = legality::DatalogLegality::candidate_for::<E>();
    let mut old_rules = Vec::new();
    let mut next_hold = 0;
    for restriction in legality::DatalogLegality::restrictions_for::<E>() {
        let mut scratch = Vec::new();
        let root = legality::DatalogLegality::translate_holds(
            &restriction.condition.bind(event),
            &card,
            &holder,
            legality::DatalogLegality::CARD_VAR,
            &candidate.head,
            &mut scratch,
            &mut next_hold,
        )
        .unwrap();
        old_rules.append(&mut scratch);
        let mut body = vec![
            frogmyr::Literal::Pos(candidate.head.clone()),
            frogmyr::Literal::Neg(root),
        ];
        if !restriction.unwaivable {
            body.push(frogmyr::Literal::Neg(frogmyr::Atom {
                rel: legality::DatalogLegality::WAIVED,
                terms: vec![
                    frogmyr::Term::Val(Value::Sym(*E::ID)),
                    frogmyr::Term::Var(legality::DatalogLegality::CARD_VAR),
                    frogmyr::Term::Var(legality::DatalogLegality::PLAYER_VAR),
                    frogmyr::Term::Val(Value::Sym(restriction.id.card)),
                ],
            }));
        }
        old_rules.push(frogmyr::Rule {
            head: frogmyr::Atom {
                rel: legality::DatalogLegality::VIOLATES,
                terms: vec![
                    frogmyr::Term::Val(Value::Sym(*E::ID)),
                    frogmyr::Term::Var(legality::DatalogLegality::CARD_VAR),
                    frogmyr::Term::Var(legality::DatalogLegality::PLAYER_VAR),
                    frogmyr::Term::Val(Value::Sym(restriction.id.card)),
                ],
            },
            body,
        });
    }
    let new_rules =
        translate_restrictions(&legality::DatalogLegality::restrictions_for::<E>(), *E::ID);
    assert_eq!(
        new_rules.iter().filter(|rule| *rule.head.rel == "violates").count(),
        expected_violates,
        "one translated violates rule per restriction"
    );
    assert_eq!(
        legality::DatalogLegality::compare_rule_sets(
            answers,
            event,
            viewer,
            old_rules,
            new_rules.clone(),
        ),
        Ok(()),
        "the new translation must agree with the production translator"
    );
    let facts = legality::DatalogLegality::project_facts(answers, viewer);
    let mut program_rules = vec![candidate];
    program_rules.extend(new_rules);
    frogmyr::Program {
        rules: program_rules,
    }
    .canonical()
    .evaluate(&facts)
    .unwrap()
    .iter()
    .filter(|(rel, _)| {
        *rel == legality::DatalogLegality::VIOLATES || *rel == legality::DatalogLegality::WAIVED
    })
    .map(|(rel, tuple)| (rel, tuple.to_vec()))
    .collect()
}

#[cfg(test)]
fn assert_translation_matches_verdicts<E: Event>(
    answers: &rules::Rules,
    event: &E,
    viewer: players::PlayerId,
) -> Vec<(Rel, Vec<Value>)> {
    let program = legality::DatalogLegality::build_program(answers, event).unwrap();
    let derived =
        program.evaluate(&legality::DatalogLegality::project_facts(answers, viewer)).unwrap();
    derived
        .iter()
        .filter(|(rel, _)| {
            *rel == legality::DatalogLegality::VIOLATES || *rel == legality::DatalogLegality::WAIVED
        })
        .map(|(rel, tuple)| (rel, tuple.to_vec()))
        .collect()
}

#[cfg(test)]
mod tests {
    use frogmyr::Value;

    use crate::BATTLEFIELD;
    use crate::events;
    use crate::legality;
    use crate::players;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;
    use vocabulary::rules::traits::event::Event;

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
                    legality::DatalogLegality::VIOLATES,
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

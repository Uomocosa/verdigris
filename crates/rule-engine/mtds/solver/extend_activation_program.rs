use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rel;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::logic::event::Event;

use crate::abilities;
use crate::cards;
use crate::datalog;
use crate::datalog::traits::datalog_event::DatalogEvent;
use crate::events;
use crate::rules;
use crate::zones;

pub fn extend_activation_program<E: DatalogEvent>(
    answers: &rules::Rules,
    program: &mut frogmyr::Program,
    event: &E,
) -> Option<Value> {
    if E::ID != events::Activate::ID {
        return None;
    }
    let candidate_head =
        datalog::Solver::candidate_for::<E>().into_iter().next().map(|rule| rule.head)?;
    let ability = match event.arg(events::Activate::ABILITY) {
        Some(rules::ArgValue::Amount(index)) => Some(index),
        _ => None,
    };
    let keyed = |rel: Rel| Atom {
        rel,
        terms: vec![
            Term::Var(datalog::Solver::X_VAR),
            Term::Var(datalog::Solver::Y_VAR),
            Term::Var(datalog::Solver::ABILITY_VAR),
            Term::Var("I"),
        ],
    };
    let mut head = keyed(datalog::Solver::VIOLATES);
    head.terms.insert(0, Term::Val(Value::Sym(*E::ID)));
    program.rules.push(Rule {
        head,
        body: vec![
            Literal::Pos(candidate_head),
            Literal::Pos(keyed(datalog::Solver::ADDED_ACTIVATE)),
            Literal::Neg(keyed(datalog::Solver::WAIVED_ACTIVATE)),
        ],
    });
    let only_if = event
        .arg(events::Activate::PERMANENT)
        .and_then(|value| value.entity())
        .zip(ability)
        .and_then(|(permanent, index)| {
            let found = answers.entities.get(permanent).ok()?;
            let definition = found.get::<cards::CardDefinition>()?;
            let in_zone = found.get::<zones::InZone>()?;
            let ability = definition
                .ordered_activated_abilities()
                .get(usize::try_from(index).ok()?)
                .cloned()?;
            match ability {
                abilities::ActivatedAbility::Effect {
                    zone, instructions, ..
                } if answers.zones.contains(zone, **in_zone) => instructions.only_if,
                _ => None,
            }
        });
    if let Some(condition) = only_if {
        let mut next_hold = program
            .rules
            .iter()
            .filter_map(|rule| datalog::Solver::holds_index(rule.head.rel))
            .max()
            .map_or(0, |last| last.saturating_add(1));
        if let Ok(rules) =
            datalog::Solver::activation_only_if_rules(&condition, event, &mut next_hold)
        {
            program.rules.extend(rules);
        }
    }
    ability.map(|index| Value::Int(i64::from(index)))
}

#[cfg(test)]
mod tests {
    use frogmyr::Program;
    use frogmyr::Value;

    use frogmyr::Literal;

    use crate::BATTLEFIELD;
    use crate::datalog;
    use crate::events;
    use crate::testing::DISOWNED_ANCESTOR;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;

    use super::extend_activation_program;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([DISOWNED_ANCESTOR]), P2]);
        let [ancestor] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DISOWNED_ANCESTOR)?;
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let mut program = Program { rules: Vec::new() };
            let activate = events::Activate {
                permanent: *ancestor,
                player: p1.id,
                permanent_symbols: 1,
                ability: 0,
            };
            assert_eq!(
                extend_activation_program(&answers.rules, &mut program, &activate),
                Some(Value::Int(0))
            );
            assert!(program.rules.iter().any(|rule| *rule.head.rel == "violates"));
            assert!(
                program.rules.iter().any(|rule| rule.body.iter().any(|literal| match literal {
                    Literal::Pos(atom) => atom.rel == datalog::Solver::ADDED_ACTIVATE,
                    Literal::Neg(_) | Literal::Cmp(..) | Literal::Count { .. } => false,
                })),
                "the ADDED_ACTIVATE bridge stays after the restriction rewrite"
            );
            assert!(
                program
                    .rules
                    .iter()
                    .any(|rule| rule.head.rel.starts_with("holds_") || rule.head.terms.len() == 5)
            );
            let mut other = Program { rules: Vec::new() };
            let play = events::Play {
                card: *ancestor,
                player: p1.id,
            };
            assert_eq!(
                extend_activation_program(&answers.rules, &mut other, &play),
                None
            );
            assert_eq!(other.rules, Vec::new());
        })
        .unwrap();
        Ok(())
    }
}

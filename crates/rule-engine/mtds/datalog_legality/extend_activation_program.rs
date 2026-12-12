use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rel;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::logic::event::Event;

use crate::abilities;
use crate::cards;
use crate::events;
use crate::legality;
use crate::legality_rules;
use crate::rules;
use crate::zones;

pub fn extend_activation_program<E: Event>(
    answers: &rules::Rules,
    program: &mut frogmyr::Program,
    event: &E,
) -> Option<Value> {
    if E::ID != events::Activate::ID {
        return None;
    }
    let ability = match event.arg(events::Activate::ABILITY) {
        Some(rules::ArgValue::Amount(index)) => Some(index),
        _ => None,
    };
    let keyed = |rel: Rel| Atom {
        rel,
        terms: vec![
            Term::Var(legality::DatalogLegality::CARD_VAR),
            Term::Var(legality::DatalogLegality::PLAYER_VAR),
            Term::Var(legality::DatalogLegality::ABILITY_VAR),
            Term::Var("I"),
        ],
    };
    let mut head = keyed(legality::DatalogLegality::VIOLATES);
    head.terms.insert(0, Term::Val(Value::Sym(*E::ID)));
    program.rules.push(Rule {
        head,
        body: vec![
            Literal::Pos(legality::DatalogLegality::candidate_for::<E>().head),
            Literal::Pos(keyed(legality::DatalogLegality::ADDED_ACTIVATE)),
            Literal::Neg(keyed(legality::DatalogLegality::WAIVED_ACTIVATE)),
        ],
    });
    program.rules.extend(legality_rules::r117_1b_activate_ability::r117_1b_activate_ability());
    program.rules.extend(legality_rules::r602_2_activate_ability::r602_2_activate_ability());
    program.rules.extend(legality_rules::r602_5b_activate_ability::r602_5b_activate_ability());
    program.rules.extend(legality_rules::r602_5d_activate_ability::r602_5d_activate_ability());
    program
        .rules
        .extend(legality_rules::r107_5_r107_6_permanent_symbols::r107_5_r107_6_permanent_symbols());
    let only_if = event
        .arg(events::Activate::PERMANENT)
        .and_then(|value| value.entity())
        .zip(ability)
        .and_then(|(permanent, index)| {
            let found = answers.entities.get(permanent).ok()?;
            let definition = found.get::<cards::CardDefinition>()?;
            let in_zone = found.get::<zones::InZone>()?;
            let ability = legality::DatalogLegality::ordered_activated_abilities(definition)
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
            .filter_map(|rule| legality::DatalogLegality::holds_index(rule.head.rel))
            .max()
            .map_or(0, |last| last.saturating_add(1));
        if let Ok(rules) =
            legality::DatalogLegality::activation_only_if_rules(&condition, event, &mut next_hold)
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

    use crate::BATTLEFIELD;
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
                extend_activation_program(answers, &mut program, &activate),
                Some(Value::Int(0))
            );
            assert!(program.rules.iter().any(|rule| *rule.head.rel == "violates"));
            assert!(program.rules.iter().any(|rule| rule.head.terms.last()
                == Some(&frogmyr::Term::Val(Value::from(
                    events::activate::ONCE_EACH_TURN
                )))));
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
            assert_eq!(extend_activation_program(answers, &mut other, &play), None);
            assert_eq!(other.rules, Vec::new());
        })
        .unwrap();
        Ok(())
    }
}

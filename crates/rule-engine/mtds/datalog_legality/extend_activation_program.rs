use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rel;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::logic::event::Event;

use crate::events;
use crate::legality;
use crate::legality_rules;
use crate::rules;

pub fn extend_activation_program<E: Event>(
    program: &mut frogmyr::Program,
    event: &E,
) -> Option<Value> {
    if E::ID != events::Activate::ID {
        return None;
    }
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
    program.rules.extend(legality_rules::r602_5d_activate_ability::r602_5d_activate_ability());
    program
        .rules
        .extend(legality_rules::r107_5_r107_6_permanent_symbols::r107_5_r107_6_permanent_symbols());
    match event.arg(events::Activate::ABILITY) {
        Some(rules::ArgValue::Amount(index)) => Some(Value::Int(i64::from(index))),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use frogmyr::Program;
    use frogmyr::Value;

    use crate::events;
    use vocabulary::terms;

    use super::extend_activation_program;

    #[test]
    fn test_usage() {
        let mut program = Program { rules: Vec::new() };
        let activate = events::Activate {
            permanent: Entity::PLACEHOLDER,
            player: terms::PlayerId(Entity::PLACEHOLDER),
            permanent_symbols: 1,
            ability: 0,
        };
        assert_eq!(
            extend_activation_program(&mut program, &activate),
            Some(Value::Int(0))
        );
        assert!(program.rules.iter().any(|rule| *rule.head.rel == "violates"));
        assert!(
            program
                .rules
                .iter()
                .any(|rule| rule.head.rel.starts_with("holds_") || rule.head.terms.len() == 5)
        );
        let mut other = Program { rules: Vec::new() };
        let play = events::Play {
            card: Entity::PLACEHOLDER,
            player: terms::PlayerId(Entity::PLACEHOLDER),
        };
        assert_eq!(extend_activation_program(&mut other, &play), None);
        assert_eq!(other.rules, Vec::new());
    }
}

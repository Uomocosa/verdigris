use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::logic::event::Event;

use crate::events;
use crate::legality;
use crate::rules;

pub fn activation_only_if_rules<E: Event>(
    condition: &rules::Condition,
    event: &E,
    next_hold: &mut usize,
) -> Result<Vec<Rule>, legality::TranslationError> {
    if E::ID != events::Activate::ID {
        return Err(legality::TranslationError::Untranslatable(
            condition.clone(),
        ));
    }
    let candidate = legality::DatalogLegality::candidate_for::<E>().head;
    let card = rules::ArgRef::Arg(events::Activate::PERMANENT);
    let holder = rules::ArgRef::Arg(events::Activate::PLAYER);
    let bound = condition.bind(event);
    let mut holds = Vec::new();
    let root = legality::DatalogLegality::translate_holds(
        &bound,
        &card,
        &holder,
        legality::DatalogLegality::CARD_VAR,
        &candidate,
        &mut holds,
        next_hold,
    )?;
    holds.push(Rule {
        head: Atom {
            rel: legality::DatalogLegality::VIOLATES,
            terms: vec![
                Term::Val(Value::Sym(*events::Activate::ID)),
                Term::Var(legality::DatalogLegality::CARD_VAR),
                Term::Var(legality::DatalogLegality::PLAYER_VAR),
                Term::Var(legality::DatalogLegality::ABILITY_VAR),
                Term::Val(Value::from(events::activate::ONLY_IF)),
            ],
        },
        body: vec![
            Literal::Pos(candidate),
            Literal::Neg(root),
            Literal::Neg(Atom {
                rel: legality::DatalogLegality::WAIVED_ACTIVATE,
                terms: vec![
                    Term::Var(legality::DatalogLegality::CARD_VAR),
                    Term::Var(legality::DatalogLegality::PLAYER_VAR),
                    Term::Var(legality::DatalogLegality::ABILITY_VAR),
                    Term::Val(Value::from(events::activate::ONLY_IF)),
                ],
            }),
        ],
    });
    Ok(holds)
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use frogmyr::Facts;
    use frogmyr::Program;
    use frogmyr::Value;
    use vocabulary::logic::event::Event;
    use vocabulary::terms;

    use crate::abilities;
    use crate::events;
    use crate::legality;
    use crate::rules;
    use crate::testing::STEELING_STANCE;

    use super::activation_only_if_rules;

    const ACTIVATION: events::Activate = events::Activate {
        permanent: Entity::PLACEHOLDER,
        player: terms::PlayerId(Entity::PLACEHOLDER),
        permanent_symbols: 0,
        ability: 0,
    };

    #[test]
    fn test_usage() {
        let mut next_hold = 0;
        let rules = activation_only_if_rules(
            &rules::has_priority(events::Activate::PLAYER),
            &ACTIVATION,
            &mut next_hold,
        )
        .unwrap();
        assert_eq!(next_hold, 1);
        assert_eq!(rules.len(), 2);
        assert_eq!(
            rules[1].head.terms.last(),
            Some(&frogmyr::Term::Val(Value::from(events::activate::ONLY_IF)))
        );
        let program = Program { rules };
        let mut facts = Facts::default();
        let bits = Entity::PLACEHOLDER.to_bits();
        let _ = facts.add(
            frogmyr::Rel("candidate"),
            vec![
                Value::Sym(*events::Activate::ID),
                Value::Entity(bits),
                Value::Entity(bits),
                Value::Int(0),
            ],
        );
        let verdict = [
            Value::Sym(*events::Activate::ID),
            Value::Entity(bits),
            Value::Entity(bits),
            Value::Int(0),
            Value::from(events::activate::ONLY_IF),
        ];
        assert!(
            program
                .evaluate(&facts)
                .unwrap()
                .contains(&legality::DatalogLegality::VIOLATES, &verdict)
        );
        let _ = facts.add(
            legality::DatalogLegality::PRIORITY,
            vec![Value::Entity(bits)],
        );
        assert!(
            !program
                .evaluate(&facts)
                .unwrap()
                .contains(&legality::DatalogLegality::VIOLATES, &verdict)
        );
    }

    #[test]
    fn boast_and_forecast_only_if_translate() {
        let mut next_hold = 0;
        let boast_like =
            vocabulary::card_text::happened(vocabulary::THIS.provided(vocabulary::ATTACK))
                .this_turn();
        let boast_rules =
            activation_only_if_rules(&boast_like, &ACTIVATION, &mut next_hold).unwrap();
        let attack_happened = frogmyr::Atom {
            rel: legality::DatalogLegality::HAPPENED,
            terms: vec![
                frogmyr::Term::Var("T"),
                frogmyr::Term::Var("S"),
                frogmyr::Term::Val(frogmyr::Value::Sym("508.1a/attack")),
                frogmyr::Term::Val(frogmyr::Value::Sym("attacker")),
                frogmyr::Term::Var(legality::DatalogLegality::CARD_VAR),
            ],
        };
        assert!(
            boast_rules.iter().any(|rule| {
                rule.body
                    .iter()
                    .any(|literal| *literal == frogmyr::Literal::Pos(attack_happened.clone()))
            }),
            "CR 702.142a: boast only_if should translate to a happened(attack) history hold"
        );
        let forecast_only_if =
            legality::DatalogLegality::ordered_activated_abilities(&(STEELING_STANCE.definition)())
                .into_iter()
                .find_map(|ability| match ability {
                    abilities::ActivatedAbility::Effect { instructions, .. } => {
                        instructions.only_if
                    }
                    abilities::ActivatedAbility::Mana { .. } => None,
                })
                .unwrap();
        let forecast_rules =
            activation_only_if_rules(&forecast_only_if, &ACTIVATION, &mut next_hold).unwrap();
        let step_atom = frogmyr::Atom {
            rel: legality::DatalogLegality::STEP,
            terms: vec![frogmyr::Term::Val(frogmyr::Value::Sym("Upkeep"))],
        };
        assert!(
            forecast_rules.iter().any(|rule| {
                rule.body.iter().any(|literal| *literal == frogmyr::Literal::Pos(step_atom.clone()))
            }),
            "CR 702.57b: forecast only_if should translate to a step(Upkeep) atom"
        );
    }
}

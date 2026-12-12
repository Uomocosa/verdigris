use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::logic::event::Event;

use crate::events;
use crate::legality;
use crate::legality_rules;

pub fn registry_base<E: Event>() -> Vec<Rule> {
    let mut rules = Vec::new();
    if E::ID == events::Activate::ID
        || E::ID == events::Attack::ID
        || E::ID == events::Play::ID
        || E::ID == events::Cast::ID
        || E::ID == events::DeclareBlocker::ID
        || E::ID == events::AssignCombatDamage::ID
    {
        let is_activation = E::ID == events::Activate::ID;
        let candidate = legality::DatalogLegality::candidate_for::<E>();
        let Some((card, holder)) = legality::DatalogLegality::event_refs::<E>() else {
            return rules;
        };
        let mut next_hold = 0;
        for restriction in legality::DatalogLegality::restrictions_for::<E>() {
            let mut scratch = Vec::new();
            let mut scratch_next = next_hold;
            let shape = if is_activation {
                restriction.condition.clone()
            } else {
                legality::DatalogLegality::bind_legality_shape(&restriction.condition)
            };
            let Ok(root) = legality::DatalogLegality::translate_holds(
                &shape,
                &card,
                &holder,
                legality::DatalogLegality::CARD_VAR,
                &candidate.head,
                &mut scratch,
                &mut scratch_next,
            ) else {
                continue;
            };
            rules.append(&mut scratch);
            next_hold = scratch_next;
            let mut body = vec![Literal::Pos(candidate.head.clone()), Literal::Neg(root)];
            if !restriction.unwaivable {
                body.push(Literal::Neg(Atom {
                    rel: if is_activation {
                        legality::DatalogLegality::WAIVED_ACTIVATE
                    } else {
                        legality::DatalogLegality::WAIVED
                    },
                    terms: if is_activation {
                        vec![
                            Term::Var(legality::DatalogLegality::CARD_VAR),
                            Term::Var(legality::DatalogLegality::PLAYER_VAR),
                            Term::Var(legality::DatalogLegality::ABILITY_VAR),
                            Term::Val(Value::Sym(restriction.id.card)),
                        ]
                    } else {
                        vec![
                            Term::Val(Value::Sym(*E::ID)),
                            Term::Var(legality::DatalogLegality::CARD_VAR),
                            Term::Var(legality::DatalogLegality::PLAYER_VAR),
                            Term::Val(Value::Sym(restriction.id.card)),
                        ]
                    },
                }));
            }
            let mut head_terms = vec![
                Term::Val(Value::Sym(*E::ID)),
                Term::Var(legality::DatalogLegality::CARD_VAR),
                Term::Var(legality::DatalogLegality::PLAYER_VAR),
            ];
            if is_activation {
                head_terms.push(Term::Var(legality::DatalogLegality::ABILITY_VAR));
            }
            head_terms.push(Term::Val(Value::Sym(restriction.id.card)));
            rules.push(Rule {
                head: Atom {
                    rel: legality::DatalogLegality::VIOLATES,
                    terms: head_terms,
                },
                body,
            });
        }
    } else if E::ID == events::BecomeTarget::ID {
        rules.extend(legality_rules::r601_2c_become_target::r601_2c_become_target());
    } else if E::ID == events::Discard::ID {
        rules.extend(legality_rules::r701_9a_discard::r701_9a_discard());
    }
    rules
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::legality;
    use frogmyr::Facts;
    use frogmyr::Program;
    use frogmyr::Value;
    use vocabulary::logic::event::Event;

    use super::registry_base;

    #[test]
    fn test_usage() {
        let activation = registry_base::<events::Activate>();
        assert_eq!(
            activation.iter().filter(|rule| *rule.head.rel == "violates").count(),
            9,
            "one translated violates rule per Activate restriction"
        );
        assert!(
            activation.iter().any(|rule| rule.body.iter().any(|literal| matches!(
                literal,
                frogmyr::Literal::Pos(atom) if *atom.rel == *vocabulary::datalog::constants::EVENT_ARG
            ))),
            "the cached base keeps 602.5a's per-query permanent_symbols condition"
        );
        assert_eq!(
            registry_base::<events::Play>()
                .iter()
                .filter(|rule| *rule.head.rel == "violates")
                .count(),
            8,
            "one translated violates rule per Play restriction"
        );
        assert_eq!(
            registry_base::<events::Attack>()
                .iter()
                .filter(|rule| *rule.head.rel == "violates")
                .count(),
            4,
            "one translated violates rule per Attack restriction"
        );
        assert_eq!(
            registry_base::<events::Cast>()
                .iter()
                .filter(|rule| *rule.head.rel == "violates")
                .count(),
            5,
            "one translated violates rule per Cast restriction"
        );
        assert_eq!(
            registry_base::<events::DeclareBlocker>()
                .iter()
                .filter(|rule| *rule.head.rel == "violates")
                .count(),
            3,
            "one translated violates rule per DeclareBlocker restriction"
        );
        let become_target = registry_base::<events::BecomeTarget>();
        assert_eq!(
            become_target.iter().filter(|rule| *rule.head.rel == "violates").count(),
            0,
            "BecomeTarget has no base restrictions, only the player-target candidate rule"
        );
        assert!(
            become_target.iter().any(|rule| *rule.head.rel == "candidate"),
            "player targets have player facts, not object facts"
        );
        let discard = registry_base::<events::Discard>();
        assert_eq!(
            discard.iter().filter(|rule| *rule.head.rel == "violates").count(),
            0,
            "Discard has no base restrictions, only the player-source candidate rule"
        );
        assert!(
            discard.iter().any(|rule| *rule.head.rel == "candidate"),
            "the discard source is a player, who has no object fact"
        );
        let violates = activation.iter().find(|rule| *rule.head.rel == "violates").unwrap();
        assert_eq!(
            violates.head.terms.len(),
            5,
            "an Activate verdict is keyed by ability: violates(event, card, player, ability, id)"
        );
        assert!(violates.body.iter().any(|literal| matches!(
            literal,
            frogmyr::Literal::Neg(atom) if *atom.rel == *legality::DatalogLegality::WAIVED_ACTIVATE
        )));
    }

    #[test]
    fn activation_verdicts_are_keyed_by_ability() {
        let program = Program {
            rules: registry_base::<events::Activate>(),
        };
        let (card, player) = (Value::Entity(1), Value::Entity(2));
        let sick = Value::Sym(events::activate::SUMMONING_SICK.card);
        let mut base = Facts::default();
        for index in [0, 1] {
            let _ = base.add(
                frogmyr::Rel("candidate"),
                vec![
                    Value::Sym(*events::Activate::ID),
                    card,
                    player,
                    Value::Int(index),
                ],
            );
        }
        for held in ["creature", "summoning_sick"] {
            let _ = base.add(legality::DatalogLegality::HAS, vec![card, Value::Sym(held)]);
        }
        let violates = |permanent_symbols: i64, waived: Option<i64>, ability: i64| {
            let mut facts = base.clone();
            let _ = facts.add(
                vocabulary::datalog::constants::EVENT_ARG,
                vec![
                    Value::Sym("permanent_symbols"),
                    Value::Int(permanent_symbols),
                ],
            );
            if let Some(index) = waived {
                let _ = facts.add(
                    legality::DatalogLegality::WAIVED_ACTIVATE,
                    vec![card, player, Value::Int(index), sick],
                );
            }
            let key = [
                Value::Sym(*events::Activate::ID),
                card,
                player,
                Value::Int(ability),
                sick,
            ];
            program.evaluate(&facts).unwrap().contains(&legality::DatalogLegality::VIOLATES, &key)
        };
        assert_eq!(
            (
                violates(0, None, 0),
                violates(0, None, 1),
                violates(1, None, 0),
                violates(1, Some(0), 0),
                violates(1, Some(0), 1),
            ),
            (false, false, true, false, true),
            "602.5a is per ability: only the tap ability violates, and waiving ability 0 does not waive ability 1"
        );
    }
}

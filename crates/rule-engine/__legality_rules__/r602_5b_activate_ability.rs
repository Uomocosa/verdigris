use vocabulary::terms;

use crate::legality::prelude::*;

/// 602.5b If an activated ability has a restriction on its use (for example, “Activate only once
/// each turn”), the restriction continues to apply to that object even if its controller changes.
///
/// # See also
///
/// 602.5c If an object acquires an activated ability with a restriction on its use from another
/// object, that restriction applies only to that ability as acquired from that object. It doesn’t
/// apply to other, identically worded abilities.
///
/// 400.7 An object that moves from one zone to another becomes a new object with no memory of, or
/// relation to, its previous existence. This rule has the following exceptions.
///
/// 702.142a A boast ability is a special kind of activated ability. “Boast — [Cost]: [Effect]”
/// means “[Cost]: [Effect]. Activate only if this creature attacked this turn and only once each
/// turn.”
///
/// 702.177a An exhaust ability is a special kind of activated ability. “Exhaust — [Cost]:
/// [Effect]” means “[Cost]: [Effect]. Activate only once.”
///
/// # Notes
///
/// The per-ability limit is a condition (`ActivationLimitIs`) and the activation history is
/// `ActivationWasUsed`: `did_activate(Turn, Seq, Permanent, Player, Ab)` from the recorded
/// `Activate` rows, with `Window::ThisTurn` joining `turn_number(T)` and `Window::Ever` not. The
/// permanent is the history key, so 602.5b keeps the restriction across a control change and 400.7
/// forgets it when the object leaves and returns (a new entity). The activator is deliberately not
/// joined to the candidate's player: the restriction belongs to the object. 602.5c's
/// gained-ability provenance is the known index-shift limitation documented on
/// `events::Activate::ABILITY`.
pub fn r602_5b_activate_ability() -> Vec<rules::Restriction> {
    vec![
        forbid(
            rules::Condition::ActivationLimitIs(
                Activate::ABILITY,
                terms::ActivationLimit::OnceEachTurn,
            ) & rules::Condition::ActivationWasUsed(Activate::ABILITY, terms::Window::ThisTurn),
        )
        .citing(activate::ONCE_EACH_TURN),
        forbid(
            rules::Condition::ActivationLimitIs(Activate::ABILITY, terms::ActivationLimit::Once)
                & rules::Condition::ActivationWasUsed(Activate::ABILITY, terms::Window::Ever),
        )
        .citing(activate::ONCE),
    ]
}

#[cfg(test)]
mod tests {
    use frogmyr::Atom;
    use frogmyr::Facts;
    use frogmyr::Literal;
    use frogmyr::Program;
    use frogmyr::Rule;
    use frogmyr::Term;
    use frogmyr::Value;
    use vocabulary::logic::event::Event;

    use crate::legality::DatalogLegality;

    use super::*;

    const CARD: Value = Value::Entity(1);
    const PLAYER: Value = Value::Entity(2);
    const OTHER_PLAYER: Value = Value::Entity(3);
    const ABILITY: Value = Value::Int(0);

    fn translated_rules() -> Vec<Rule> {
        let candidate = DatalogLegality::candidate_for::<events::Activate>().head;
        let mut rules = Vec::new();
        let mut next = 0;
        for restriction in r602_5b_activate_ability() {
            let root = DatalogLegality::translate_holds(
                &restriction.condition,
                &rules::ArgRef::Arg(Activate::PERMANENT),
                &rules::ArgRef::Arg(Activate::PLAYER),
                DatalogLegality::CARD_VAR,
                &candidate,
                &mut rules,
                &mut next,
            )
            .unwrap();
            rules.push(Rule {
                head: Atom {
                    rel: DatalogLegality::VIOLATES,
                    terms: vec![
                        Term::Val(Value::Sym(*events::Activate::ID)),
                        Term::Var(DatalogLegality::CARD_VAR),
                        Term::Var(DatalogLegality::PLAYER_VAR),
                        Term::Var(DatalogLegality::ABILITY_VAR),
                        Term::Val(Value::from(restriction.id)),
                    ],
                },
                body: vec![
                    Literal::Pos(candidate.clone()),
                    Literal::Neg(root),
                    Literal::Neg(Atom {
                        rel: DatalogLegality::WAIVED_ACTIVATE,
                        terms: vec![
                            Term::Var(DatalogLegality::CARD_VAR),
                            Term::Var(DatalogLegality::PLAYER_VAR),
                            Term::Var(DatalogLegality::ABILITY_VAR),
                            Term::Val(Value::from(restriction.id)),
                        ],
                    }),
                ],
            });
        }
        rules
    }

    fn violates(id: rules::RestrictionId, facts: &Facts) -> bool {
        Program {
            rules: translated_rules(),
        }
        .evaluate(facts)
        .unwrap()
        .contains(
            &DatalogLegality::VIOLATES,
            &[
                Value::Sym(*events::Activate::ID),
                CARD,
                PLAYER,
                ABILITY,
                Value::from(id),
            ],
        )
    }

    fn facts(limit: Option<&'static str>, activation: Option<(i64, Value)>) -> Facts {
        let mut facts = Facts::default();
        let _ = facts.add(
            frogmyr::Rel("candidate"),
            vec![Value::Sym(*events::Activate::ID), CARD, PLAYER, ABILITY],
        );
        let _ = facts.add(DatalogLegality::TURN_NUMBER, vec![Value::Int(1)]);
        if let Some(limit) = limit {
            let _ = facts.add(
                DatalogLegality::ACTIVATION_LIMIT,
                vec![CARD, ABILITY, Value::Sym(limit)],
            );
        }
        if let Some((turn, activator)) = activation {
            let _ = facts.add(
                DatalogLegality::DID_ACTIVATE,
                vec![Value::Int(turn), Value::Int(0), CARD, activator, ABILITY],
            );
        }
        facts
    }

    #[test]
    fn test_usage() {
        let restrictions = r602_5b_activate_ability();
        assert_eq!(restrictions.len(), 2);
        assert_eq!(restrictions[0].id, activate::ONCE_EACH_TURN);
        assert_eq!(restrictions[1].id, activate::ONCE);
        assert_eq!(
            restrictions[0].condition,
            !(rules::Condition::ActivationLimitIs(
                Activate::ABILITY,
                terms::ActivationLimit::OnceEachTurn,
            ) & rules::Condition::ActivationWasUsed(Activate::ABILITY, terms::Window::ThisTurn,))
        );
    }

    #[test]
    fn translation_matches_the_rule() {
        let translated = translated_rules();
        for relation in [
            DatalogLegality::ACTIVATION_LIMIT,
            DatalogLegality::DID_ACTIVATE,
            DatalogLegality::TURN_NUMBER,
        ] {
            assert!(
                translated.iter().any(|rule| rule.body.iter().any(|literal| match literal {
                    Literal::Pos(atom) | Literal::Neg(atom) => atom.rel == relation,
                    Literal::Cmp(..) | Literal::Count { .. } => false,
                })),
                "{relation:?} must be in the translated body"
            );
        }
    }

    #[test]
    fn once_each_turn_counts_only_the_current_turn() {
        assert!(violates(
            events::activate::ONCE_EACH_TURN,
            &facts(Some("once_each_turn"), Some((1, PLAYER)))
        ));
        assert!(!violates(
            events::activate::ONCE_EACH_TURN,
            &facts(Some("once_each_turn"), Some((0, PLAYER)))
        ));
    }

    #[test]
    fn once_counts_every_turn_and_follows_the_object_across_a_control_change() {
        assert!(violates(
            events::activate::ONCE,
            &facts(Some("once"), Some((0, OTHER_PLAYER)))
        ));
        assert!(!violates(
            events::activate::ONCE,
            &facts(Some("once_each_turn"), Some((1, PLAYER)))
        ));
        assert!(!violates(
            events::activate::ONCE,
            &facts(None, Some((0, PLAYER)))
        ));
    }
}

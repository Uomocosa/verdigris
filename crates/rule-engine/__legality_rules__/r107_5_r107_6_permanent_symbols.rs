use vocabulary::terms;

use crate::legality::prelude::*;

/// 107.5. The tap symbol is {T}. The tap symbol in an activation cost means “Tap this permanent.”
/// A permanent that’s already tapped can’t be tapped again to pay the cost. A creature’s activated
/// ability with the tap symbol in its activation cost can’t be activated unless the creature has
/// been under its controller’s control continuously since their most recent turn began. See rule
/// 302.6.
///
/// 107.6. The untap symbol is {Q}. The untap symbol in an activation cost means “Untap this
/// permanent.” A permanent that’s already untapped can’t be untapped again to pay the cost. A
/// creature’s activated ability with the untap symbol in its activation cost can’t be activated
/// unless the creature has been under its controller’s control continuously since their most
/// recent turn began. See rule 302.6.
///
/// # See also
///
/// 110.1. A permanent is a card or token on the battlefield. A permanent remains on the
/// battlefield indefinitely. A card or token becomes a permanent as it enters the battlefield and
/// it stops being a permanent as it’s moved to another zone by an effect or rule.
///
/// 701.26a To tap a permanent, turn it sideways from an upright position. Only untapped
/// permanents can be tapped.
///
/// 701.26b To untap a permanent, rotate it back to the upright position from a sideways position.
/// Only tapped permanents can be untapped.
///
/// # Notes
///
/// “This permanent” (107.5, 107.6) is only a permanent on the battlefield (110.1), so a {T}/{Q}
/// ability cannot be paid off the battlefield either. The cost symbol is a per-ability condition
/// (`ActivationPermanentKind`); the tapped/untapped and battlefield questions are ordinary
/// `Has` conditions. Paying the symbol itself (tapping or untapping) stays in the activation
/// system.
pub fn r107_5_r107_6_permanent_symbols() -> Vec<rules::Restriction> {
    vec![
        forbid(
            Activate::PERMANENT.is::<cards::Tapped>()
                & rules::Condition::ActivationPermanentKind(
                    Activate::ABILITY,
                    terms::PermanentActivation::Tap,
                ),
        )
        .citing(activate::TAP_SYMBOL_ON_TAPPED),
        forbid(
            !Activate::PERMANENT.is::<cards::Tapped>()
                & rules::Condition::ActivationPermanentKind(
                    Activate::ABILITY,
                    terms::PermanentActivation::Untap,
                ),
        )
        .citing(activate::UNTAP_SYMBOL_ON_UNTAPPED),
        forbid(
            !Activate::PERMANENT.is::<cards::OnBattlefield>()
                & Activate::PERMANENT_SYMBOLS.is_amount(rules::greater_than(0)),
        )
        .citing(activate::PERMANENT_SYMBOL_OFF_BATTLEFIELD),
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

    fn translated_rules() -> Vec<Rule> {
        let candidate = DatalogLegality::candidate_for::<events::Activate>().head;
        let mut rules = Vec::new();
        let mut next = 0;
        for restriction in r107_5_r107_6_permanent_symbols() {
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
                Value::Int(0),
                Value::from(id),
            ],
        )
    }

    fn facts(kind: Option<&'static str>, is_tapped: bool, is_on_battlefield: bool) -> Facts {
        let mut facts = Facts::default();
        let _ = facts.add(
            frogmyr::Rel("candidate"),
            vec![
                Value::Sym(*events::Activate::ID),
                CARD,
                PLAYER,
                Value::Int(0),
            ],
        );
        if let Some(kind) = kind {
            let _ = facts.add(
                DatalogLegality::ACTIVATION_PERMANENT_KIND,
                vec![CARD, Value::Int(0), Value::Sym(kind)],
            );
            let _ = facts.add(
                DatalogLegality::ACTIVATION_PERMANENT_SYMBOLS,
                vec![CARD, Value::Int(0), Value::Int(1)],
            );
            let _ = facts.add(
                frogmyr::Rel("event_arg"),
                vec![Value::Sym("permanent_symbols"), Value::Int(1)],
            );
        }
        if is_tapped {
            let _ = facts.add(
                DatalogLegality::HAS,
                vec![CARD, Value::Sym(DatalogLegality::TAPPED)],
            );
        }
        if is_on_battlefield {
            let _ = facts.add(
                DatalogLegality::HAS,
                vec![CARD, Value::Sym(DatalogLegality::ON_BATTLEFIELD)],
            );
        }
        facts
    }

    #[test]
    fn test_usage() {
        let restrictions = r107_5_r107_6_permanent_symbols();
        assert_eq!(restrictions.len(), 3);
        assert_eq!(restrictions[0].id, activate::TAP_SYMBOL_ON_TAPPED);
        assert_eq!(restrictions[1].id, activate::UNTAP_SYMBOL_ON_UNTAPPED);
        assert_eq!(
            restrictions[2].id,
            activate::PERMANENT_SYMBOL_OFF_BATTLEFIELD
        );
        assert_eq!(
            restrictions[0].condition,
            !(Activate::PERMANENT.is::<cards::Tapped>()
                & rules::Condition::ActivationPermanentKind(
                    Activate::ABILITY,
                    terms::PermanentActivation::Tap,
                ))
        );
    }

    #[test]
    fn translation_matches_the_rule() {
        let translated = translated_rules();
        for relation in [
            DatalogLegality::ACTIVATION_PERMANENT_KIND,
            DatalogLegality::HAS,
            frogmyr::Rel("event_arg"),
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
    fn a_tap_symbol_needs_an_untapped_permanent() {
        assert!(violates(
            events::activate::TAP_SYMBOL_ON_TAPPED,
            &facts(Some("tap"), true, true)
        ));
        assert!(!violates(
            events::activate::UNTAP_SYMBOL_ON_UNTAPPED,
            &facts(Some("tap"), true, true)
        ));
        assert!(
            !violates(
                events::activate::TAP_SYMBOL_ON_TAPPED,
                &facts(Some("tap"), false, true)
            ),
            "an untapped permanent can pay a tap symbol"
        );
    }

    #[test]
    fn an_untap_symbol_needs_a_tapped_permanent() {
        assert!(violates(
            events::activate::UNTAP_SYMBOL_ON_UNTAPPED,
            &facts(Some("untap"), false, true)
        ));
        assert!(!violates(
            events::activate::TAP_SYMBOL_ON_TAPPED,
            &facts(Some("untap"), false, true)
        ));
    }

    #[test]
    fn a_permanent_symbol_cannot_be_paid_off_the_battlefield() {
        assert!(violates(
            events::activate::PERMANENT_SYMBOL_OFF_BATTLEFIELD,
            &facts(Some("tap"), false, false)
        ));
        assert!(!violates(
            events::activate::PERMANENT_SYMBOL_OFF_BATTLEFIELD,
            &facts(None, false, false)
        ));
    }
}

use frogmyr::Atom;
use frogmyr::CmpOp;
use frogmyr::Literal;
use frogmyr::Rel;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::logic::event::Event;

use crate::events;
use crate::legality::DatalogLegality;
use crate::rules;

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
/// ability cannot be paid off the battlefield either. Whether the cost has {T} or {Q} is a
/// per-ability fact (`activation_permanent_kind`), not an event argument, so no `Condition` can
/// read it; the restrictions are written by hand with the per-ability verdict key
/// `violates(602.2/activate-ability, C, P, Ab, I)`. Paying the symbol itself (tapping or untapping)
/// stays in the activation system.
pub fn r107_5_r107_6_permanent_symbols() -> Vec<Rule> {
    let violates = |id: rules::RestrictionId, extra: Vec<Literal>| {
        let mut body = vec![Literal::Pos(Atom {
            rel: Rel("candidate"),
            terms: vec![
                Term::Val(Value::Sym(*events::Activate::ID)),
                Term::Var(DatalogLegality::CARD_VAR),
                Term::Var(DatalogLegality::PLAYER_VAR),
                Term::Var(DatalogLegality::ABILITY_VAR),
            ],
        })];
        body.extend(extra);
        body.push(Literal::Neg(Atom {
            rel: DatalogLegality::WAIVED_ACTIVATE,
            terms: vec![
                Term::Var(DatalogLegality::CARD_VAR),
                Term::Var(DatalogLegality::PLAYER_VAR),
                Term::Var(DatalogLegality::ABILITY_VAR),
                Term::Val(Value::from(id)),
            ],
        }));
        Rule {
            head: Atom {
                rel: DatalogLegality::VIOLATES,
                terms: vec![
                    Term::Val(Value::Sym(*events::Activate::ID)),
                    Term::Var(DatalogLegality::CARD_VAR),
                    Term::Var(DatalogLegality::PLAYER_VAR),
                    Term::Var(DatalogLegality::ABILITY_VAR),
                    Term::Val(Value::from(id)),
                ],
            },
            body,
        }
    };
    let symbol_kind = |kind: &'static str| {
        Literal::Pos(Atom {
            rel: DatalogLegality::ACTIVATION_PERMANENT_KIND,
            terms: vec![
                Term::Var(DatalogLegality::CARD_VAR),
                Term::Var(DatalogLegality::ABILITY_VAR),
                Term::Val(Value::Sym(kind)),
            ],
        })
    };
    let tapped = |is_tapped: bool| {
        let atom = Atom {
            rel: DatalogLegality::HAS,
            terms: vec![
                Term::Var(DatalogLegality::CARD_VAR),
                Term::Val(Value::Sym(DatalogLegality::TAPPED)),
            ],
        };
        if is_tapped {
            Literal::Pos(atom)
        } else {
            Literal::Neg(atom)
        }
    };
    vec![
        violates(
            events::activate::TAP_SYMBOL_ON_TAPPED,
            vec![symbol_kind("tap"), tapped(true)],
        ),
        violates(
            events::activate::UNTAP_SYMBOL_ON_UNTAPPED,
            vec![symbol_kind("untap"), tapped(false)],
        ),
        violates(
            events::activate::PERMANENT_SYMBOL_OFF_BATTLEFIELD,
            vec![
                Literal::Pos(Atom {
                    rel: DatalogLegality::ACTIVATION_PERMANENT_SYMBOLS,
                    terms: vec![
                        Term::Var(DatalogLegality::CARD_VAR),
                        Term::Var(DatalogLegality::ABILITY_VAR),
                        Term::Var("N"),
                    ],
                }),
                Literal::Cmp(Term::Var("N"), CmpOp::Gt, Term::Val(Value::Int(0))),
                Literal::Neg(Atom {
                    rel: DatalogLegality::HAS,
                    terms: vec![
                        Term::Var(DatalogLegality::CARD_VAR),
                        Term::Val(Value::Sym(DatalogLegality::ON_BATTLEFIELD)),
                    ],
                }),
            ],
        ),
    ]
}

#[cfg(test)]
mod tests {
    use frogmyr::Facts;
    use frogmyr::Program;
    use frogmyr::Value;
    use vocabulary::logic::event::Event;

    use crate::events;
    use crate::legality::DatalogLegality;
    use crate::rules;

    use super::r107_5_r107_6_permanent_symbols;

    const CARD: Value = Value::Entity(1);
    const PLAYER: Value = Value::Entity(2);

    fn violates(id: rules::RestrictionId, facts: &Facts) -> bool {
        let program = Program {
            rules: r107_5_r107_6_permanent_symbols(),
        };
        program.evaluate(facts).unwrap().contains(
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
        let rules = r107_5_r107_6_permanent_symbols();
        assert_eq!(rules.len(), 3);
        assert!(
            !violates(
                events::activate::TAP_SYMBOL_ON_TAPPED,
                &facts(Some("tap"), false, true)
            ),
            "an untapped permanent can pay a tap symbol"
        );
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

use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rel;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::logic::event::Event;

use crate::events;
use crate::legality::DatalogLegality;
use crate::rules;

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
/// The per-ability limit is projected as `activation_limit(C, Ab, once_each_turn|once)`, and the
/// activation history as `did_activate(Turn, Seq, Permanent, Player, Ab)` from the recorded
/// `Activate` rows. The permanent is the history key, so 602.5b keeps the restriction across a
/// control change and 400.7 forgets it when the object leaves and returns (a new entity). The
/// activator is deliberately not joined to the candidate's player: the restriction belongs to the
/// object, not to the player who activated it. 602.5c's gained-ability provenance is the known
/// index-shift limitation documented on `events::Activate::ABILITY`.
pub fn r602_5b_activate_ability() -> Vec<Rule> {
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
    let activated = |limit: &'static str, same_turn: bool| {
        let mut extra = vec![
            Literal::Pos(Atom {
                rel: DatalogLegality::ACTIVATION_LIMIT,
                terms: vec![
                    Term::Var(DatalogLegality::CARD_VAR),
                    Term::Var(DatalogLegality::ABILITY_VAR),
                    Term::Val(Value::Sym(limit)),
                ],
            }),
            Literal::Pos(Atom {
                rel: DatalogLegality::DID_ACTIVATE,
                terms: vec![
                    Term::Var("T"),
                    Term::Var("S"),
                    Term::Var(DatalogLegality::CARD_VAR),
                    Term::Var("AP"),
                    Term::Var(DatalogLegality::ABILITY_VAR),
                ],
            }),
        ];
        if same_turn {
            extra.push(Literal::Pos(Atom {
                rel: DatalogLegality::TURN_NUMBER,
                terms: vec![Term::Var("T")],
            }));
        }
        extra
    };
    vec![
        violates(
            events::activate::ONCE_EACH_TURN,
            activated("once_each_turn", true),
        ),
        violates(events::activate::ONCE, activated("once", false)),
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

    use super::r602_5b_activate_ability;

    const CARD: Value = Value::Entity(1);
    const PLAYER: Value = Value::Entity(2);
    const OTHER_PLAYER: Value = Value::Entity(3);
    const ABILITY: Value = Value::Int(0);

    fn violates(id: rules::RestrictionId, facts: &Facts) -> bool {
        let program = Program {
            rules: r602_5b_activate_ability(),
        };
        program.evaluate(facts).unwrap().contains(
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
        let rules = r602_5b_activate_ability();
        assert_eq!(rules.len(), 2);
        assert_eq!(
            rules[0].head.terms.last(),
            Some(&frogmyr::Term::Val(Value::from(
                events::activate::ONCE_EACH_TURN
            )))
        );
        assert!(!violates(
            events::activate::ONCE_EACH_TURN,
            &facts(Some("once_each_turn"), None)
        ));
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

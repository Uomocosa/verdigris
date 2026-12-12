use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rel;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::logic::event::Event;

use crate::events;
use crate::legality::DatalogLegality;

/// 602.5d Activated abilities that read “Activate only as a sorcery” mean the player must follow
/// the timing rules for casting a sorcery spell, though the ability isn’t actually a sorcery. The
/// player doesn’t actually need to have a sorcery card that they could cast.
///
/// # See also
///
/// 307.5. If a spell, ability, or effect states that a player can do something only “any time they
/// could cast a sorcery” or “only as a sorcery,” it means only that the player must have priority,
/// it must be during the main phase of their turn, and the stack must be empty. The player doesn’t
/// need to have a sorcery card they could cast. Effects that would preclude that player from
/// casting a sorcery spell don’t affect the player’s capability to perform that action (unless the
/// action is actually casting a sorcery spell).
///
/// 605.3a A player may activate an activated mana ability whenever they have priority, whenever
/// they are casting a spell or activating an ability that requires a mana payment, or whenever a
/// rule or effect asks for a mana payment, even if it’s in the middle of casting or resolving a
/// spell or activating or resolving an ability.
///
/// # Notes
///
/// Priority is 117.1b’s own restriction (`r117_1b_activate_ability`), so this file checks only
/// the three timing conditions 307.5 names: main phase, empty stack, active player. Whether the
/// ability is sorcery-speed is a per-ability fact (`activation_timing`), not an event argument, so
/// no `Condition` can read it; the restriction is written by hand with the per-ability verdict key
/// `violates(602.2/activate-ability, C, P, Ab, I)`.
pub fn r602_5d_activate_ability() -> Vec<Rule> {
    let id = events::activate::SORCERY_TIMING;
    let violates = |extra: Vec<Literal>| {
        let mut body = vec![
            Literal::Pos(Atom {
                rel: Rel("candidate"),
                terms: vec![
                    Term::Val(Value::Sym(*events::Activate::ID)),
                    Term::Var(DatalogLegality::CARD_VAR),
                    Term::Var(DatalogLegality::PLAYER_VAR),
                    Term::Var(DatalogLegality::ABILITY_VAR),
                ],
            }),
            Literal::Pos(Atom {
                rel: DatalogLegality::ACTIVATION_TIMING,
                terms: vec![
                    Term::Var(DatalogLegality::CARD_VAR),
                    Term::Var(DatalogLegality::ABILITY_VAR),
                    Term::Val(Value::Sym("Sorcery")),
                ],
            }),
            Literal::Neg(Atom {
                rel: DatalogLegality::ACTIVATION_IS_MANA_ABILITY,
                terms: vec![
                    Term::Var(DatalogLegality::CARD_VAR),
                    Term::Var(DatalogLegality::ABILITY_VAR),
                ],
            }),
        ];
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
    let not_step = |step: &'static str| {
        Literal::Neg(Atom {
            rel: Rel("step"),
            terms: vec![Term::Val(Value::Sym(step))],
        })
    };
    let not_player_fact = |relation: Rel| {
        Literal::Neg(Atom {
            rel: relation,
            terms: vec![Term::Var(DatalogLegality::PLAYER_VAR)],
        })
    };
    vec![
        violates(vec![
            not_step(vocabulary::datalog::constants::PRECOMBAT_MAIN),
            not_step(vocabulary::datalog::constants::POSTCOMBAT_MAIN),
        ]),
        violates(vec![not_player_fact(Rel("stack_empty"))]),
        violates(vec![not_player_fact(DatalogLegality::ACTIVE)]),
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

    use super::r602_5d_activate_ability;

    const CARD: Value = Value::Entity(1);
    const PLAYER: Value = Value::Entity(2);

    fn violates(facts: &Facts) -> bool {
        let program = Program {
            rules: r602_5d_activate_ability(),
        };
        program.evaluate(facts).unwrap().contains(
            &DatalogLegality::VIOLATES,
            &[
                Value::Sym(*events::Activate::ID),
                CARD,
                PLAYER,
                Value::Int(0),
                Value::from(events::activate::SORCERY_TIMING),
            ],
        )
    }

    fn facts(
        timing: &'static str,
        step: &'static str,
        is_stack_empty: bool,
        is_active: bool,
        is_mana_ability: bool,
    ) -> Facts {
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
        let _ = facts.add(
            DatalogLegality::ACTIVATION_TIMING,
            vec![CARD, Value::Int(0), Value::Sym(timing)],
        );
        let _ = facts.add(frogmyr::Rel("step"), vec![Value::Sym(step)]);
        if is_stack_empty {
            let _ = facts.add(frogmyr::Rel("stack_empty"), vec![PLAYER]);
        }
        if is_active {
            let _ = facts.add(DatalogLegality::ACTIVE, vec![PLAYER]);
        }
        if is_mana_ability {
            let _ = facts.add(
                DatalogLegality::ACTIVATION_IS_MANA_ABILITY,
                vec![CARD, Value::Int(0)],
            );
        }
        facts
    }

    #[test]
    fn test_usage() {
        let rules = r602_5d_activate_ability();
        assert_eq!(rules.len(), 3);
        assert!(rules.iter().all(|rule| {
            rule.head.terms.last()
                == Some(&frogmyr::Term::Val(Value::from(
                    events::activate::SORCERY_TIMING,
                )))
        }));
        assert!(!violates(&facts(
            "Sorcery",
            vocabulary::datalog::constants::PRECOMBAT_MAIN,
            true,
            true,
            false
        )));
    }

    #[test]
    fn a_sorcery_speed_ability_needs_main_phase_empty_stack_and_own_turn() {
        let main = vocabulary::datalog::constants::PRECOMBAT_MAIN;
        assert!(violates(&facts(
            "Sorcery",
            "DeclareAttackers",
            true,
            true,
            false
        )));
        assert!(violates(&facts("Sorcery", main, false, true, false)));
        assert!(violates(&facts("Sorcery", main, true, false, false)));
    }

    #[test]
    fn instant_speed_and_mana_abilities_are_not_restricted() {
        assert!(!violates(&facts(
            "Instant",
            "DeclareAttackers",
            false,
            false,
            false
        )));
        assert!(
            !violates(&facts("Sorcery", "DeclareAttackers", false, false, true)),
            "605.3a ignores timing restrictions for mana abilities"
        );
    }
}

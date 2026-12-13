use vocabulary::terms;

use crate::legality::prelude::*;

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
/// the three timing conditions 307.5 names: main phase, empty stack, active player. The three
/// cases fold into one restriction id so the Datalog and Rust paths emit `SORCERY_TIMING` once;
/// “sorcery speed” and the 605.3a mana exception are per-ability conditions.
pub fn r602_5d_activate_ability() -> Vec<rules::Restriction> {
    vec![
        forbid(
            rules::Condition::ActivationTiming(Activate::ABILITY, terms::Timing::Sorcery)
                & !rules::Condition::ActivationIsManaAbility(Activate::ABILITY)
                & (!main_phase() | !stack_empty() | !rules::active_player(Activate::PLAYER)),
        )
        .citing(activate::SORCERY_TIMING),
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
        for restriction in r602_5d_activate_ability() {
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

    fn violates(facts: &Facts) -> bool {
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
        if step == PRECOMBAT_MAIN || step == POSTCOMBAT_MAIN {
            let _ = facts.add(DatalogLegality::MAIN_STEP, vec![Value::Sym(step)]);
        }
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
        let restrictions = r602_5d_activate_ability();
        assert_eq!(restrictions.len(), 1);
        assert_eq!(restrictions[0].id, activate::SORCERY_TIMING);
        assert_eq!(
            restrictions[0].condition,
            !(rules::Condition::ActivationTiming(Activate::ABILITY, terms::Timing::Sorcery)
                & !rules::Condition::ActivationIsManaAbility(Activate::ABILITY)
                & (!main_phase() | !stack_empty() | !rules::active_player(Activate::PLAYER)))
        );
    }

    #[test]
    fn translation_matches_the_rule() {
        let translated = translated_rules();
        for relation in [
            DatalogLegality::MAIN_STEP,
            DatalogLegality::STACK_EMPTY,
            DatalogLegality::ACTIVE,
            DatalogLegality::ACTIVATION_TIMING,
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
    fn a_sorcery_speed_ability_needs_main_phase_empty_stack_and_own_turn() {
        let main = PRECOMBAT_MAIN;
        assert!(!violates(&facts("Sorcery", main, true, true, false)));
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

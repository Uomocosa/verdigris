use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rel;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::logic::event::Event;

use crate::events;
use crate::legality::DatalogLegality;

/// 117.1b A player may activate an activated ability any time they have priority.
///
/// # See also
///
/// 117.2e Resolving spells and abilities may instruct players to make choices or take actions, or
/// may allow players to activate mana abilities. Even if a player is doing so, no player has
/// priority while a spell or ability is resolving. See rule 608, “Resolving Spells and Abilities.”
///
/// 605.3a A player may activate an activated mana ability whenever they have priority, whenever
/// they are casting a spell or activating an ability that requires a mana payment, or whenever a
/// rule or effect asks for a mana payment, even if it’s in the middle of casting or resolving a
/// spell or activating or resolving an ability.
///
/// # Notes
///
/// 605.3a's mana-ability exception cannot be a translated `Condition`: whether an ability is a
/// mana ability is a per-ability fact (`activation_is_mana_ability`), not an event argument. This
/// file therefore writes the restriction by hand, with the same per-ability verdict key
/// `violates(602.2/activate-ability, C, P, Ab, I)` as the translated restrictions.
pub fn r117_1b_activate_ability() -> Vec<Rule> {
    let id = events::activate::NO_PRIORITY;
    vec![Rule {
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
        body: vec![
            Literal::Pos(Atom {
                rel: Rel("candidate"),
                terms: vec![
                    Term::Val(Value::Sym(*events::Activate::ID)),
                    Term::Var(DatalogLegality::CARD_VAR),
                    Term::Var(DatalogLegality::PLAYER_VAR),
                    Term::Var(DatalogLegality::ABILITY_VAR),
                ],
            }),
            Literal::Neg(Atom {
                rel: DatalogLegality::PRIORITY,
                terms: vec![Term::Var(DatalogLegality::PLAYER_VAR)],
            }),
            Literal::Neg(Atom {
                rel: DatalogLegality::ACTIVATION_IS_MANA_ABILITY,
                terms: vec![
                    Term::Var(DatalogLegality::CARD_VAR),
                    Term::Var(DatalogLegality::ABILITY_VAR),
                ],
            }),
            Literal::Neg(Atom {
                rel: DatalogLegality::WAIVED_ACTIVATE,
                terms: vec![
                    Term::Var(DatalogLegality::CARD_VAR),
                    Term::Var(DatalogLegality::PLAYER_VAR),
                    Term::Var(DatalogLegality::ABILITY_VAR),
                    Term::Val(Value::from(id)),
                ],
            }),
        ],
    }]
}

#[cfg(test)]
mod tests {
    use frogmyr::Facts;
    use frogmyr::Program;
    use frogmyr::Value;
    use vocabulary::logic::event::Event;

    use crate::events;
    use crate::legality::DatalogLegality;

    use super::r117_1b_activate_ability;

    const CARD: Value = Value::Entity(1);
    const PLAYER: Value = Value::Entity(2);

    fn violates(facts: &Facts) -> bool {
        let program = Program {
            rules: r117_1b_activate_ability(),
        };
        program.evaluate(facts).unwrap().contains(
            &DatalogLegality::VIOLATES,
            &[
                Value::Sym(*events::Activate::ID),
                CARD,
                PLAYER,
                Value::Int(0),
                Value::from(events::activate::NO_PRIORITY),
            ],
        )
    }

    fn facts(has_priority: bool, is_mana_ability: bool) -> Facts {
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
        if has_priority {
            let _ = facts.add(DatalogLegality::PRIORITY, vec![PLAYER]);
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
        let rules = r117_1b_activate_ability();
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].head.terms.len(), 5);
        assert_eq!(
            rules[0].head.terms.last(),
            Some(&frogmyr::Term::Val(Value::from(
                events::activate::NO_PRIORITY
            )))
        );
        assert!(violates(&facts(false, false)));
        assert!(!violates(&facts(true, false)));
        assert!(
            !violates(&facts(false, true)),
            "605.3a lets a player activate a mana ability without priority"
        );
    }

    #[test]
    fn a_waiver_removes_the_restriction() {
        let mut waived = facts(false, false);
        let _ = waived.add(
            DatalogLegality::WAIVED_ACTIVATE,
            vec![
                CARD,
                PLAYER,
                Value::Int(0),
                Value::from(events::activate::NO_PRIORITY),
            ],
        );
        assert!(!violates(&waived));
    }
}

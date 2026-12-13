use crate::legality::prelude::*;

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
/// 605.3a's mana-ability exception is a per-ability question (`ActivationIsManaAbility`): the
/// answer comes from the ability's printed cost, not from a component of the permanent. Both
/// halves of 117.1b are now ordinary restriction conditions, so waivers and the Rust legality
/// evaluator see the same `NO_PRIORITY` id as the Datalog verdict.
pub fn r117_1b_activate_ability() -> Vec<rules::Restriction> {
    vec![
        forbid(
            !Activate::PLAYER.has_priority()
                & !rules::Condition::ActivationIsManaAbility(Activate::ABILITY),
        )
        .citing(activate::NO_PRIORITY),
    ]
}

#[cfg(test)]
mod tests {
    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;

    use crate::legality;

    use super::*;

    #[test]
    fn test_usage() {
        let restrictions = r117_1b_activate_ability();
        assert_eq!(restrictions.len(), 1);
        assert_eq!(restrictions[0].id, activate::NO_PRIORITY);
        assert_eq!(
            restrictions[0].condition,
            !(!Activate::PLAYER.has_priority()
                & !rules::Condition::ActivationIsManaAbility(Activate::ABILITY))
        );
    }

    #[test]
    fn translation_matches_the_per_ability_facts() {
        let candidate = legality::DatalogLegality::candidate_for::<events::Activate>().head;
        let card = rules::ArgRef::Arg(Activate::PERMANENT);
        let holder = rules::ArgRef::Arg(Activate::PLAYER);
        let mut holds = Vec::new();
        let mut next = 0;
        for restriction in r117_1b_activate_ability() {
            let root = legality::DatalogLegality::translate_holds(
                &restriction.condition,
                &card,
                &holder,
                legality::DatalogLegality::CARD_VAR,
                &candidate,
                &mut holds,
                &mut next,
            )
            .unwrap();
            assert!(root.rel.starts_with("holds_"));
        }
        assert!(
            holds.iter().any(|rule| rule.body.contains(&Literal::Pos(Atom {
                rel: legality::DatalogLegality::PRIORITY,
                terms: vec![Term::Var(legality::DatalogLegality::PLAYER_VAR)],
            })))
        );
        assert!(
            holds.iter().any(|rule| rule.body.contains(&Literal::Pos(Atom {
                rel: legality::DatalogLegality::ACTIVATION_IS_MANA_ABILITY,
                terms: vec![
                    Term::Var(legality::DatalogLegality::CARD_VAR),
                    Term::Var(legality::DatalogLegality::ABILITY_VAR),
                ],
            })))
        );
    }
}

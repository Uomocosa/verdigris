use crate::legality::prelude::*;

/// 602.2. To activate an ability is to put it onto the stack and pay its costs, so that it will
/// eventually resolve and have its effect. Only an object’s controller (or its owner, if it
/// doesn’t have a controller) can activate its activated ability unless the object specifically
/// says otherwise. Activating an ability follows the steps listed below, in order. If, at any
/// point during the activation of an ability, a player is unable to comply with any of those
/// steps, the activation is illegal; the game returns to the moment before that ability started
/// to be activated (see rule 732, “Handling Illegal Actions”). Announcements and payments can’t be
/// altered after they’ve been made.
///
/// # See also
///
/// 108.4. A card doesn’t have a controller unless that card represents a permanent or spell; in
/// those cases, its controller is determined by the rules for permanents or spells. See rules
/// 110.2 and 112.2.
///
/// 108.4a If anything asks for the controller of a card that doesn’t have one (because it’s not a
/// permanent or spell), use its owner instead.
///
/// # Notes
///
/// On the battlefield (`has(C, on_battlefield)`) the object has a controller, so the activating
/// player must be it (`controller(C, P)`); a card in any other zone has no controller (108.4), so
/// its owner activates it (108.4a, `owner(C, P)`). Both cases fold into one restriction so the id
/// is emitted once; `ControllerIs` and `is_owned_by` are ordinary translatable conditions now.
pub fn r602_2_activate_ability() -> Vec<rules::Restriction> {
    vec![
        forbid(
            (Activate::PERMANENT.is::<cards::OnBattlefield>()
                & !rules::Condition::ControllerIs(rules::ArgRef::Arg(Activate::PLAYER)))
                | (!Activate::PERMANENT.is::<cards::OnBattlefield>()
                    & !Activate::PERMANENT.is_owned_by(Activate::PLAYER)),
        )
        .citing(activate::NOT_CONTROLLER),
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

    use crate::BATTLEFIELD;
    use crate::actions;
    use crate::legality::DatalogLegality;
    use crate::testing::DISOWNED_ANCESTOR;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;

    use super::*;

    const CARD: Value = Value::Entity(1);
    const PLAYER: Value = Value::Entity(2);
    const OTHER: Value = Value::Entity(3);

    fn translated_rules() -> Vec<Rule> {
        let candidate = DatalogLegality::candidate_for::<events::Activate>().head;
        let mut rules = Vec::new();
        let mut next = 0;
        for restriction in r602_2_activate_ability() {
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
                Value::from(events::activate::NOT_CONTROLLER),
            ],
        )
    }

    fn facts(on_battlefield: bool, controller: Value, owner: Value) -> Facts {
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
        if on_battlefield {
            let _ = facts.add(
                DatalogLegality::HAS,
                vec![CARD, Value::Sym(DatalogLegality::ON_BATTLEFIELD)],
            );
        }
        let _ = facts.add(DatalogLegality::CONTROLLER, vec![CARD, controller]);
        let _ = facts.add(DatalogLegality::OWNER, vec![CARD, owner]);
        facts
    }

    #[test]
    fn test_usage() {
        let restrictions = r602_2_activate_ability();
        assert_eq!(restrictions.len(), 1);
        assert_eq!(restrictions[0].id, activate::NOT_CONTROLLER);
        assert_eq!(
            restrictions[0].condition,
            !((Activate::PERMANENT.is::<cards::OnBattlefield>()
                & !rules::Condition::ControllerIs(rules::ArgRef::Arg(Activate::PLAYER)))
                | (!Activate::PERMANENT.is::<cards::OnBattlefield>()
                    & !Activate::PERMANENT.is_owned_by(Activate::PLAYER)))
        );
    }

    #[test]
    fn translation_matches_the_rule() {
        let translated = translated_rules();
        for relation in [
            DatalogLegality::HAS,
            DatalogLegality::CONTROLLER,
            DatalogLegality::OWNER,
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
    fn a_permanent_is_activated_by_its_controller() {
        assert!(!violates(&facts(true, PLAYER, PLAYER)));
        assert!(violates(&facts(true, OTHER, PLAYER)));
    }

    #[test]
    fn a_card_outside_the_battlefield_is_activated_by_its_owner() {
        assert!(!violates(&facts(false, OTHER, PLAYER)));
        assert!(violates(&facts(false, PLAYER, OTHER)));
    }

    #[test]
    fn an_opponents_permanent_cannot_be_activated() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1, P2.battlefield([DISOWNED_ANCESTOR])]);
        let [ancestor] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(DISOWNED_ANCESTOR)?;
        game.act(
            p1,
            actions::Action::ActivateAbility {
                source: ancestor.into(),
                ability: vocabulary::terms::AbilityIndex(0),
            },
        )?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotActivateAbility {
                permanent: ancestor.into()
            })
        );
        let verdict = game.read_rules(|answers, _legal| {
            let event = events::Activate {
                permanent: *ancestor,
                player: p1.id,
                permanent_symbols: 1,
                ability: 0,
            };
            DatalogLegality::legality(answers, &event, p1.id).unwrap()
        });
        assert!(
            matches!(
                verdict,
                Some(Some(rules::Legality::Illegal(ref reasons)))
                    if reasons.contains(&rules::Why::Restriction(events::activate::NOT_CONTROLLER))
            ),
            "the controller rejection is the Datalog 602.2 restriction: {verdict:?}"
        );
        Ok(())
    }
}

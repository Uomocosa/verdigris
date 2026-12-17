use crate::rules::prelude::*;

/// 510.1c. A blocked creature assigns its combat damage to the creatures blocking it. If no
/// creatures are currently blocking it (if, for example, they were destroyed or removed from
/// combat), it assigns no combat damage. If exactly one creature is blocking it, it assigns all
/// its combat damage to that creature. If two or more creatures are blocking it, it assigns its
/// combat damage to those creatures divided as its controller chooses among them.
///
/// # Notes
///
/// This restriction covers the blocked-attacker direction only: the target of an
/// `AssignCombatDamage` must block its source (`Blocking` is stored on the blocker and lists
/// the attackers it blocks, so the target points to the source through it). The
/// blocking-creature direction (510.1d) is enforced procedurally through the legal targets of
/// each `RequiredCombatDamage` choice, not through this restriction.
pub fn r510_1c_assign_combat_damage() -> Vec<rules::Restriction> {
    vec![
        forbid(
            !AssignCombatDamage::TARGET.points_to::<cards::Blocking>(AssignCombatDamage::SOURCE),
        )
        .citing(assign_combat_damage::NOT_A_BLOCKER),
    ]
}

#[cfg(test)]
mod tests {
    use crate::datalog::assert_datalog::assert_datalog;
    use crate::datalog::relations::*;
    use frogmyr::Value;
    use vocabulary::logic::event::Event;

    use crate::cross_checks;
    use crate::datalog;

    use crate::BATTLEFIELD;
    use crate::players;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TYPHOID_RATS;
    use crate::testing::TestResult;
    use crate::turns;

    use super::*;

    #[test]
    fn test_usage() {
        let restrictions = r510_1c_assign_combat_damage();
        assert_eq!(restrictions.len(), 1);
        assert_eq!(restrictions[0].id, assign_combat_damage::NOT_A_BLOCKER);
        assert_eq!(
            restrictions[0].condition,
            !!AssignCombatDamage::TARGET.points_to::<cards::Blocking>(AssignCombatDamage::SOURCE)
        );
    }

    #[test]
    fn translation_matches_the_rule() {
        let datalog_rules = rules![
            violates(AssignCombatDamage::ID, X, Y, assign_combat_damage::NOT_A_BLOCKER)
                <- candidate(AssignCombatDamage::ID, X, Y), !blocking(X, Y),
                   !waived(AssignCombatDamage::ID, X, Y, assign_combat_damage::NOT_A_BLOCKER)
        ];
        assert_datalog!(r510_1c_assign_combat_damage(), datalog_rules);
    }

    #[test]
    fn production_translation_agrees_with_the_new_path() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TYPHOID_RATS]),
            P2.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS]),
        ]);
        let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS)?;
        let [blocker, bystander] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([rats]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority(), p2.declare_blockers([(blocker, rats)])])?;
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let verdicts = |target| {
                let event = events::AssignCombatDamage {
                    target,
                    source: *rats,
                    amount: 1,
                };
                cross_checks::assert_translation_matches::assert_new_translation_matches_old(
                    answers, &event, viewer, 1,
                )
            };
            let violation = |target: bevy::prelude::Entity| {
                (
                    datalog::Solver::VIOLATES,
                    vec![
                        Value::Sym(*events::AssignCombatDamage::ID),
                        Value::Entity(target.to_bits()),
                        Value::Entity(rats.to_bits()),
                        Value::Sym(assign_combat_damage::NOT_A_BLOCKER.card),
                    ],
                )
            };
            assert!(
                !verdicts(*blocker).contains(&violation(*blocker)),
                "a blocker may be assigned the damage of the attacker it blocks"
            );
            assert!(
                verdicts(*bystander).contains(&violation(*bystander)),
                "a creature that is not blocking cannot be assigned the damage"
            );
        })
        .unwrap();
        Ok(())
    }
}

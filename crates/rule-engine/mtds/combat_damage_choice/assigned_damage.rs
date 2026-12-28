use std::collections::{BTreeMap, BTreeSet, HashMap};

use bevy::prelude::Entity;

use crate::actions;
use crate::cards;
use crate::damage;
use crate::events;
use crate::rules;
use crate::rust;

pub fn assigned_damage(
    choice: &actions::CombatDamageChoice,
    answers: &rules::Rules,
    assignments: &[actions::DamageAssignment],
) -> Option<Vec<damage::AssignedDamage>> {
    if assignments.is_empty() {
        return None;
    }
    let mut seen: BTreeSet<Entity> = BTreeSet::new();
    let mut totals: BTreeMap<Entity, u32> = BTreeMap::new();
    let mut attributed: Vec<(Entity, Entity, u32)> = Vec::new();
    let mut proposal: HashMap<Entity, u32> = HashMap::new();
    for assignment in assignments {
        let Some(required) =
            choice.needed.iter().find(|required| required.legal.contains(&assignment.target))
        else {
            bevy::log::trace!(
                target: "verdigris::510.1",
                target = ?assignment.target,
                needed = ?choice.needed.iter().map(|required| (required.source, required.amount, &required.legal)).collect::<Vec<_>>(),
                "assignment target is legal for no attacker"
            );
            return None;
        };
        if assignment.amount == 0 || !seen.insert(assignment.target) {
            return None;
        }
        let _ = proposal.insert(assignment.target, assignment.amount);
        attributed.push((required.source, assignment.target, assignment.amount));
        totals
            .entry(required.source)
            .and_modify(|total| *total = total.saturating_add(assignment.amount))
            .or_insert(assignment.amount);
    }
    let covers_all = totals.len() == choice.needed.len()
        && choice
            .needed
            .iter()
            .all(|required| totals.get(&required.source) == Some(&required.amount));
    if !covers_all {
        bevy::log::trace!(
            target: "verdigris::510.1",
            ?totals,
            needed = ?choice.needed.iter().map(|required| (required.source, required.amount)).collect::<Vec<_>>(),
            "assignments do not cover every attacker's power"
        );
        return None;
    }
    for assignment in assignments {
        let required =
            choice.needed.iter().find(|required| required.legal.contains(&assignment.target))?;
        let attacks = answers
            .entities
            .get(required.source)
            .is_ok_and(|source| source.get::<cards::Attacking>().is_some());
        if attacks
            && !rust::Evaluator::legal_with_proposal(
                answers,
                &events::AssignCombatDamage {
                    target: assignment.target,
                    source: required.source,
                    amount: assignment.amount,
                },
                &proposal,
            )
        {
            bevy::log::trace!(
                target: "verdigris::510.1",
                target = ?assignment.target,
                source = ?required.source,
                amount = assignment.amount,
                "assignment is illegal with the proposal"
            );
            return None;
        }
    }
    Some(
        attributed
            .into_iter()
            .map(|(source, target, amount)| damage::AssignedDamage {
                source,
                target,
                amount,
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::BATTLEFIELD;
    use crate::actions;
    use crate::testing::*;
    use crate::turns;

    use super::assigned_damage;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2, ..]) = MockGame::new([
            P1.battlefield([GARRUKS_COMPANION]),
            P2.battlefield([GRIZZLY_BEARS, GIANT_SPIDER]),
        ]);
        let [companion] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GARRUKS_COMPANION)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [spider] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GIANT_SPIDER)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([companion]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([
            p1.pass_priority(),
            p2.declare_blockers([(bears, companion), (spider, companion)]),
        ])?;
        let player = p1.id;
        let source = Entity::from(companion);
        let bears_blocking = Entity::from(bears);
        let spider_blocking = Entity::from(spider);

        let choice = actions::CombatDamageChoice {
            player,
            needed: vec![actions::RequiredCombatDamage {
                source,
                amount: 2,
                legal: [bears_blocking, spider_blocking].into_iter().collect(),
            }],
        };
        let split = [
            actions::DamageAssignment {
                target: bears_blocking,
                amount: 1,
            },
            actions::DamageAssignment {
                target: spider_blocking,
                amount: 1,
            },
        ];

        game.read_rules(|answers, _legal| {
            assert!(assigned_damage(&choice, &answers.rules, &split).is_some());
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn assigned_damage_rejects_short_changed_illegal_and_repeated_targets() -> TestResult {
        let (mut game, [p1, p2, ..]) = MockGame::new([
            P1.battlefield([GARRUKS_COMPANION]),
            P2.battlefield([GRIZZLY_BEARS, GIANT_SPIDER]),
        ]);
        let [companion] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GARRUKS_COMPANION)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [spider] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GIANT_SPIDER)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([companion]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([
            p1.pass_priority(),
            p2.declare_blockers([(bears, companion), (spider, companion)]),
        ])?;
        let player = p1.id;
        let source = Entity::from(companion);
        let bears_blocking = Entity::from(bears);
        let spider_blocking = Entity::from(spider);
        let outsider = p2.id;

        let choice = actions::CombatDamageChoice {
            player,
            needed: vec![actions::RequiredCombatDamage {
                source,
                amount: 2,
                legal: [bears_blocking, spider_blocking].into_iter().collect(),
            }],
        };

        let short = [actions::DamageAssignment {
            target: bears_blocking,
            amount: 1,
        }];
        let illegal = [
            actions::DamageAssignment {
                target: bears_blocking,
                amount: 1,
            },
            actions::DamageAssignment {
                target: *outsider,
                amount: 1,
            },
        ];
        let repeated = [
            actions::DamageAssignment {
                target: bears_blocking,
                amount: 1,
            },
            actions::DamageAssignment {
                target: bears_blocking,
                amount: 1,
            },
        ];
        let zero = [actions::DamageAssignment {
            target: bears_blocking,
            amount: 0,
        }];
        game.read_rules(|answers, _legal| {
            assert!(assigned_damage(&choice, &answers.rules, &short).is_none());
            assert!(assigned_damage(&choice, &answers.rules, &illegal).is_none());
            assert!(assigned_damage(&choice, &answers.rules, &repeated).is_none());
            assert!(assigned_damage(&choice, &answers.rules, &zero).is_none());
        })
        .unwrap();
        Ok(())
    }
}

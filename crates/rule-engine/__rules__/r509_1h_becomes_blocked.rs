use std::collections::{BTreeMap, BTreeSet};

use bevy::prelude::{Commands, Entity, Has, MessageReader, MessageWriter, Query, With};
use vocabulary::logic::event::Event;

use crate::Did;
use crate::Game;
use crate::actions;
use crate::cards;
use crate::events;
use crate::players;
use crate::turns;

/// 509.1h An attacking creature with one or more creatures declared as blockers for it becomes a
/// blocked creature; one with no creatures declared as blockers for it becomes an unblocked
/// creature. This remains unchanged until the creature is removed from combat, an effect says that
/// it becomes blocked or unblocked, or the combat phase ends, whichever comes first. A creature
/// remains blocked even if all the creatures blocking it are removed from combat.
pub fn r509_1h_becomes_blocked(
    mut declared: MessageReader<Did<events::DeclareBlocker>>,
    mut actions: MessageReader<actions::PlayerAction>,
    mut became_blocked: MessageWriter<Did<events::BecomeBlocked>>,
    mut became_unblocked: MessageWriter<Did<events::BecomeUnblocked>>,
    mut commands: Commands,
    blocked_by: Query<&cards::BlockedBy>,
    attackers: Query<(Entity, Has<cards::Blocked>), With<cards::Attacking>>,
    defenders: Query<Entity, With<players::DefendingPlayer>>,
    game: Game,
) {
    let mut by_attacker: BTreeMap<Entity, BTreeSet<Entity>> = BTreeMap::new();
    for declaration in declared.read() {
        by_attacker.entry(declaration.attacker).or_default().insert(declaration.blocker);
        commands.entity(declaration.attacker).insert(cards::Blocked);
    }
    for (attacker, mut blockers) in by_attacker {
        if !attackers.get(attacker).is_ok_and(|(_, was_blocked)| was_blocked) {
            became_blocked.write(Did(events::BecomeBlocked {
                creature: attacker,
                cause: events::DeclareBlocker::ID,
            }));
        }
        if let Ok(existing) = blocked_by.get(attacker) {
            blockers.extend(existing.blockers());
        }
        if let Some(relation) = cards::BlockedBy::from_blockers(blockers) {
            commands.entity(attacker).insert(relation);
        }
    }
    let in_declare_blockers = game.turn().step() == Some(turns::Step::DeclareBlockers);
    let mut with_blockers: BTreeSet<Entity> = BTreeSet::new();
    let mut blockers_are_declared = false;
    for action in actions.read() {
        match &action.action {
            actions::Action::DeclareBlockers(assignments) => {
                blockers_are_declared = true;
                with_blockers.extend(assignments.iter().map(|assignment| assignment.attacker));
            }
            actions::Action::PassPriority
                if in_declare_blockers && defenders.get(*action.player).is_ok() =>
            {
                blockers_are_declared = true;
            }
            _ => {}
        }
    }
    if !blockers_are_declared {
        return;
    }
    let unblocked: Vec<Did<events::BecomeUnblocked>> = attackers
        .iter()
        .filter(|(attacker, blocked)| !blocked && !with_blockers.contains(attacker))
        .map(|(attacker, _)| {
            Did(events::BecomeUnblocked {
                creature: attacker,
                cause: events::DeclareBlockers::ID,
            })
        })
        .collect();
    became_unblocked.write_batch(unblocked);
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::actions;
    use crate::rules;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn declared_blockers_become_blocking_and_attacker_blocked() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TYPHOID_RATS, GRIZZLY_BEARS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS)?;
        let [bears_1] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([rats, bears_1]),
        ])?;

        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority()])?;
        let assignments = vec![
            actions::BlockAssignment {
                blocker: bears.into(),
                attacker: rats.into(),
            },
            actions::BlockAssignment {
                blocker: bears.into(),
                attacker: bears_1.into(),
            },
        ];

        game.act(p2, actions::Action::DeclareBlockers(assignments.clone()))?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotBlock {
                assignments,
                why: vec![actions::DeclarationWhy {
                    creature: Some(bears.into()),
                    why: rules::Why::BlocksMoreThanOne,
                }],
            })
        );
        assert!(!game.is_blocking(bears));
        game.play([p2.declare_blockers([(bears, rats)])])?;

        assert_eq!(
            game.get::<crate::cards::Blocking>(bears),
            Some(crate::cards::Blocking::One(rats.into()))
        );
        assert!(game.has::<crate::cards::Blocked>(rats));
        Ok(())
    }
}

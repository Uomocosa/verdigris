use std::collections::BTreeSet;

use bevy::prelude::{Entity, MessageReader, Query, ResMut, With};

use crate::Game;
use crate::abilities;
use crate::actions;
use crate::cards;
use crate::players;
use crate::rules;
use crate::stack;
use crate::turns;

/// 509.3g An ability that reads “Whenever [a creature] attacks and isn’t blocked, . . .” triggers
/// if no creatures are declared as blockers for that creature. It will trigger even if the creature
/// was never declared as an attacker (for example, if it entered the battlefield attacking). It
/// won’t trigger if the attacking creature is blocked and then all its blockers are removed from
/// combat.
///
/// # See also
///
/// 508.3f An ability that reads “Whenever [a creature] attacks and isn’t blocked, . . .” triggers
/// during the declare blockers step, not the declare attackers step. See rule 509.3g.
///
/// # Notes
///
/// 500.5. Effects that last “until end of combat” expire at the end of the combat phase, not at the
/// beginning of the end of combat step.
///
/// Murk Dwellers' fixture uses the existing `THIS.get(pt!(+2, +0))` syntax, which creates a
/// continuous effect with `Duration::UntilEndOfTurn` (`r611_2a`): it expires at end of turn for
/// now. Expressing “until end of combat” would need a `Duration::UntilEndOfCombat` variant carried
/// through the shared `PowerToughnessModified` message and every producer; expiry itself is CR
/// 500.5 and belongs to job 4b. A creature that became blocked and lost all its blockers still
/// keeps `cards::Blocked`, so it does not trigger here.
pub fn r509_3g_attacks_and_isnt_blocked(
    mut actions: MessageReader<actions::PlayerAction>,
    mut queue: ResMut<stack::TriggerQueue>,
    attackers: Query<(Entity, &cards::CardDefinition), With<cards::Attacking>>,
    blocked: Query<Entity, With<cards::Blocked>>,
    defenders: Query<Entity, With<players::DefendingPlayer>>,
    game: Game,
    answers: rules::Rules,
) {
    let in_declare_blockers = game.turn().step() == Some(turns::Step::DeclareBlockers);
    let mut blockers: BTreeSet<Entity> = BTreeSet::new();
    let mut declaration_complete = false;
    for action in actions.read() {
        match &action.action {
            actions::Action::DeclareBlockers(assignments) => {
                declaration_complete = true;
                blockers.extend(assignments.iter().map(|assignment| assignment.attacker));
            }
            actions::Action::PassPriority
                if in_declare_blockers && defenders.get(*action.player).is_ok() =>
            {
                declaration_complete = true;
                blockers.extend(blocked.iter());
            }
            _ => {}
        }
    }
    if !declaration_complete {
        return;
    }
    for (attacker, definition) in &attackers {
        if blockers.contains(&attacker) {
            continue;
        }
        for ability in definition.triggered_abilities() {
            if matches!(
                ability.event,
                abilities::TriggerEvent::AttacksAndIsntBlocked
            ) {
                queue.push_checked(attacker, ability.clone(), &answers);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::BATTLEFIELD;
    use crate::pt;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn an_unblocked_attacker_triggers_and_grows_at_declare_blockers() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([MURK_DWELLERS]), P2]);
        let [dwellers] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MURK_DWELLERS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([dwellers]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert!(game.trigger_sources().contains(&dwellers.into()));
        assert_eq!(game.pt(dwellers), Some(pt!(2, 2)));

        game.pass_priority_all();
        assert_eq!(game.pt(dwellers), Some(pt!(4, 2)));
        Ok(())
    }

    #[test]
    fn a_blocked_attacker_does_not_trigger() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([MURK_DWELLERS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [dwellers] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MURK_DWELLERS)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([dwellers]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
            p1.pass_priority(),
            p2.declare_blockers([(bears, dwellers)]),
        ])?;

        game.pass_priority_all();
        let no_triggers: [Entity; 0] = [];
        assert_eq!(game.trigger_sources(), no_triggers);
        assert_eq!(game.pt(dwellers), Some(pt!(2, 2)));
        Ok(())
    }
}

use bevy::prelude::{Entity, MessageReader, Query, ResMut, With};

use crate::Did;
use crate::cards;
use crate::events;
use crate::rules;
use crate::stack;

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
pub fn r509_3g_attacks_and_isnt_blocked(
    mut became_unblocked: MessageReader<Did<events::BecomeUnblocked>>,
    mut queue: ResMut<stack::TriggerQueue>,
    sources: Query<Entity, (With<cards::CardDefinition>, With<cards::OnBattlefield>)>,
    answers: rules::Rules,
) {
    for unblocked in became_unblocked.read() {
        queue.push_provided(&**unblocked, sources.iter(), &answers);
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

        game.pass_priority_all()?;
        game.pass_priority()?;
        assert_eq!(game.pt(dwellers), Some(pt!(4, 2)));
        Ok(())
    }

    #[test]
    fn frenzy_creature_gets_bonus_when_unblocked() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([FRENZY_SLIVER]), P2]);
        let [sliver] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FRENZY_SLIVER)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([sliver]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert!(game.trigger_sources().contains(&sliver.into()));
        assert_eq!(game.pt(sliver), Some(pt!(1, 1)));

        game.pass_priority_all()?;
        game.pass_priority()?;
        assert_eq!(game.pt(sliver), Some(pt!(2, 1)));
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

        game.pass_priority_all()?;
        let no_triggers: [Entity; 0] = [];
        assert_eq!(game.trigger_sources(), no_triggers);
        assert_eq!(game.pt(dwellers), Some(pt!(2, 2)));
        Ok(())
    }
}

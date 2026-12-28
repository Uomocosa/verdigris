use bevy::prelude::{Entity, MessageReader, Query, ResMut, With};

use crate::Did;
use crate::cards;
use crate::events;
use crate::rules;
use crate::stack;

/// 510.3a Any abilities that triggered on damage being dealt or while state-based actions are
/// performed afterward are put onto the stack before the active player gets priority; the order in
/// which they triggered doesn’t matter. (See rule 603, “Handling Triggered Abilities.”)
pub fn r510_3a_combat_damage_triggers(
    mut dealt: MessageReader<Did<events::DealDamage>>,
    mut queue: ResMut<stack::TriggerQueue>,
    sources: Query<Entity, (With<cards::CardDefinition>, With<cards::OnBattlefield>)>,
    answers: rules::Rules,
) {
    for damage in dealt.read() {
        queue.push_provided(&**damage, sources.iter(), &answers);
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::PLUS_ONE_PLUS_ONE;
    use crate::counters;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn an_unblocked_thief_draws_a_card_once_its_trigger_resolves() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([SCROLL_THIEF]), P2]);
        let [thief] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SCROLL_THIEF)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([thief]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
        ])?;

        assert_eq!(game.life(p2), 19);
        assert!(game.trigger_sources().contains(&thief.into()));
        assert_eq!(game.player(p1).cards_in(HAND).count(), 0);

        game.play([p2.pass_priority()])?;

        assert_eq!(game.player(p1).cards_in(HAND).count(), 1);

        Ok(())
    }

    #[test]
    fn conclave_sledge_captains_printed_ability_puts_that_many_counters_for_combat_damage_dealt()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([CONCLAVE_SLEDGE_CAPTAIN]), P2]);
        let [captain] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CONCLAVE_SLEDGE_CAPTAIN)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([captain]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
        ])?;
        assert_eq!(game.life(p2), 16);
        assert!(game.trigger_sources().contains(&captain.into()));
        game.play([p2.pass_priority()])?;
        assert_eq!(
            game.get::<counters::Counters>(captain).map(|held| held.get(PLUS_ONE_PLUS_ONE)),
            Some(4),
            "510.2/603.2: the printed ability puts that many (4) counters on it"
        );
        Ok(())
    }

    #[test]
    fn a_blocked_thief_dealing_damage_only_to_its_blocker_triggers_nothing() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([SCROLL_THIEF]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [thief] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SCROLL_THIEF)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([thief]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
            p1.pass_priority(),
            p2.declare_blockers([(bears, thief)]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert_eq!(game.life(p2), 20);
        assert_eq!(game.trigger_sources().len(), 0);
        assert_eq!(game.player(p1).cards_in(HAND).count(), 0);
        Ok(())
    }
}

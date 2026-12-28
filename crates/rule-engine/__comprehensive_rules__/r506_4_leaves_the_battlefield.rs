use bevy::prelude::{Commands, Entity, MessageReader, Query, Without};

use crate::Did;
use crate::cards;
use crate::events;

/// 506.4. A permanent is removed from combat if it leaves the battlefield, if its controller
/// changes, if it phases out, if an effect specifically removes it from combat, if it’s a
/// planeswalker that’s being attacked and stops being a planeswalker, if it’s a battle that’s being
/// attacked and stops being a battle, or if it’s an attacking or blocking creature that regenerates
/// (see rule 701.19), stops being a creature, or becomes a battle. A creature that’s removed from
/// combat stops being an attacking, blocking, blocked, and/or unblocked creature. A planeswalker or
/// battle that’s removed from combat stops being attacked.
///
/// # See also
///
/// 702.22f An attacking creature that’s removed from combat is also removed from the band it
/// was in.
pub fn r506_4_leaves_the_battlefield(
    mut commands: Commands,
    left_the_battlefield: Query<Entity, (cards::InCombat, Without<cards::OnBattlefield>)>,
    mut gained: MessageReader<Did<events::GainControl>>,
    mut phased_out: MessageReader<Did<events::PhaseOut>>,
    bands: Query<&cards::Band>,
) {
    let removed_from_combat: Vec<Entity> = left_the_battlefield
        .iter()
        .chain(gained.read().map(|gain| gain.object))
        .chain(phased_out.read().map(|phase| phase.permanent))
        .collect();
    for permanent in &removed_from_combat {
        if let Ok(band) = bands.get(*permanent) {
            for member in band.others(*permanent) {
                let remaining: std::collections::BTreeSet<Entity> =
                    band.members().into_iter().filter(|other| *other != *permanent).collect();
                if remaining.len() >= 2 {
                    commands.entity(member).insert(cards::Band {
                        creatures: remaining,
                    });
                } else {
                    commands.entity(member).remove::<cards::Band>();
                }
            }
        }
        commands.entity(*permanent).remove::<(
            cards::Attacking,
            cards::Blocking,
            cards::Blocked,
            cards::Band,
            cards::HadFirstStrikeAsDamageBegan,
        )>();
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn a_creature_that_leaves_the_battlefield_is_removed_from_combat() -> TestResult {
        use crate::{GRAVEYARD, HAND};

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS, MOUNTAIN]).hand([LIGHTNING_BOLT]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [mountain] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MOUNTAIN)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears]),
        ])?;
        game.play([
            p1.activate_ability(mountain.ability()).cast(bolt).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;

        assert!(game.moved(bears).to(GRAVEYARD).of(p1));
        assert!(!game.is_attacking(bears));
        Ok(())
    }

    #[test]
    fn a_creature_that_phases_out_is_removed_from_combat() -> TestResult {
        use crate::HAND;
        use crate::cards;

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]),
            P2.hand([REALITY_RIPPLE]).battlefield([ISLAND, MOUNTAIN]),
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [ripple] = game.player(p2).cards_in(HAND).exactly::<1>(REALITY_RIPPLE)?;
        let [island] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(ISLAND)?;
        let [mountain] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(MOUNTAIN)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears]),
        ])?;
        assert!(game.is_attacking(bears));
        game.play([
            p1.pass_priority(),
            p2.activate_ability(island.ability())
                .activate_ability(mountain.ability())
                .cast(ripple)
                .targeting(bears)
                .pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.has::<cards::PhasedOut>(bears), "702.26b status");
        assert!(
            !game.is_attacking(bears),
            "506.4: phases out, removed from combat immediately"
        );
        Ok(())
    }

    #[test]
    fn a_blocker_that_phases_out_is_removed_from_combat_immediately() -> TestResult {
        use crate::HAND;
        use crate::cards;

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]),
            P2.hand([REALITY_RIPPLE]).battlefield([GRIZZLY_BEARS, ISLAND, MOUNTAIN]),
        ]);
        let [attacker] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [blocker] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [ripple] = game.player(p2).cards_in(HAND).exactly::<1>(REALITY_RIPPLE)?;
        let [island] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(ISLAND)?;
        let [mountain] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(MOUNTAIN)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([attacker]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
            p1.pass_priority(),
            p2.declare_blockers([(blocker, attacker)]),
        ])?;
        assert!(game.is_blocking(blocker));
        game.play([
            p2.activate_ability(island.ability())
                .activate_ability(mountain.ability())
                .cast(ripple)
                .targeting(blocker)
                .pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.has::<cards::PhasedOut>(blocker), "702.26b status");
        assert!(
            !game.is_blocking(blocker),
            "506.4: removed from combat the moment it phases out, no pass later"
        );
        assert!(
            game.has::<cards::Blocked>(attacker),
            "509.1h: the attacker remains blocked"
        );
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(
            game.damage(blocker),
            0,
            "702.26b: phased-out blocker receives no damage"
        );
        assert_eq!(
            game.damage(attacker),
            0,
            "702.26b: phased-out blocker deals no damage"
        );
        assert_eq!(
            game.life(p2),
            20,
            "510.1c: blocked attacker with no current blockers assigns no damage"
        );
        Ok(())
    }

    #[test]
    #[ignore = "needs an instant-speed control effect: 506.4"]
    fn a_creature_that_changes_controller_is_removed_from_combat() {}
}

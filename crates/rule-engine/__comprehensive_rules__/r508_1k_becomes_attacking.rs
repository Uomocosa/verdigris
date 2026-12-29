use bevy::prelude::{Commands, MessageReader, MessageWriter, Query, ResMut, With};

use crate::Did;
use crate::Resolve;
use crate::cards;
use crate::events;
use crate::turns;

/// 508.1k Each chosen creature still controlled by the active player becomes an attacking creature.
/// It remains an attacking creature until it’s removed from combat or the combat phase ends,
/// whichever comes first. See rule 506.4.
///
/// # See also
///
/// 508.1b If the defending player controls any planeswalkers, is the protector of any battles, or
/// the game allows the active player to attack multiple other players, the active player announces
/// which player, planeswalker, or battle each of the chosen creatures is attacking.
///
/// 508.3a An ability that reads “Whenever [a creature] attacks, . . .” triggers if that creature is
/// declared as an attacker. Similarly, “Whenever [a creature] attacks [a player, planeswalker, or
/// battle], . . .” triggers if that creature is declared as an attacker attacking that player or
/// permanent. Such abilities won’t trigger if a creature is put onto the battlefield attacking.
///
/// # Notes
///
/// `cards::Attacking(player)` holds the player the creature attacks (508.1b), not its controller.
/// While the 508.1g–j cost step (`r508_1g_..._attack_costs`) still holds any chosen creature
/// in `turns::PendingAttackCosts` (every chosen creature has an entry there, cost or not),
/// this rule lets nobody through: 508.1g–j are done for all chosen creatures, then 508.1k
/// makes each of them attacking, and only then do the 508.1m triggers read the other
/// attackers (506.5, 702.83b, 702.149a). The cost step re-emits `Resolve<Attack>` for the
/// whole declaration once every entry settles (as `answer_may` does for a declined `may`),
/// and only that settled arrival inserts `Attacking` and writes `Did`.
///
/// The `ChosenToAttack` mark `r508_1a` wrote at 508.1a is removed here: from 508.1k the
/// creature is attacking, and `chosen_to_attack()` (702.154a) is about the declaration
/// window before this step, while optional attack costs are chosen and paid (508.1g-j).
///
/// `Attempt`/`Resolve`/`Did<Attack>` all carry the attacked player in `player`: 508.1a names the
/// defending player when announcing the event, and 506.2 derives the attacking player (the
/// attacker's controller) from game state for the 508.1a control restriction. This rule therefore
/// copies the event unchanged. 506.2/507.1 guarantee the defender's marker before declare
/// attackers, so no missing-marker case needs handling here.
pub fn r508_1k_becomes_attacking(
    mut declared: MessageReader<Resolve<events::Attack>>,
    mut did_declare: MessageWriter<Did<events::Attack>>,
    mut commands: Commands,
    mut pending: ResMut<turns::PendingAttackCosts>,
    attacking: Query<(), With<cards::Attacking>>,
) {
    for declared in declared.read() {
        let declaration_open = pending.iter().any(|costs| {
            !costs.costs.is_empty() || costs.locked_mana.is_some() || costs.pending_discards > 0
        });
        if declaration_open {
            bevy::log::debug!(
                target: "verdigris::508.1k",
                attacker = ?declared.attacker,
                "an attack cost is still open (508.1g-j): the whole declaration waits for 508.1k"
            );
            continue;
        }
        if let Some(index) = pending.iter().position(|costs| costs.attacker == declared.attacker) {
            pending.remove(index);
        }
        if attacking.get(declared.attacker).is_ok() {
            bevy::log::debug!(
                target: "verdigris::508.1k",
                attacker = ?declared.attacker,
                "already attacking: becoming attacking (508.1k) happens once"
            );
            continue;
        }
        commands
            .entity(declared.attacker)
            .insert(cards::Attacking(declared.player))
            .remove::<cards::ChosenToAttack>();
        did_declare.write(Did(**declared));
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::cards;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn declared_creatures_become_attacking() -> TestResult {
        const ULAMOGS_CRUSHER: Card = Card::from_reference(vocabulary::testing::ULAMOGS_CRUSHER);
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS, ULAMOGS_CRUSHER]),
            P2.battlefield([GRIZZLY_BEARS, FOREST]),
        ]);
        let [bears_1] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [crusher] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ULAMOGS_CRUSHER)?;
        let [bears_2] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [forest] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears_1, crusher]),
        ])?;

        assert!(game.is_attacking(bears_1));
        assert!(game.is_attacking(crusher));
        assert!(game.trigger_sources().contains(&crusher.into()));
        assert!(!game.is_attacking(bears_2));
        assert_eq!(
            game.get::<cards::Attacking>(bears_1).map(|attacking| *attacking),
            Some(p2.id),
            "508.1b: the declared attack names the attacked player"
        );

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.pass_priority()?;

        assert!(game.moved(forest).to(GRAVEYARD).of(p2));
        assert!(game.moved(bears_2).to(GRAVEYARD).of(p2));
        Ok(())
    }
}

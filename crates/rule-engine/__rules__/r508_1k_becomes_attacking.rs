use bevy::prelude::{Commands, MessageReader, MessageWriter};

use crate::Did;
use crate::Resolve;
use crate::cards;
use crate::events;
use crate::players;
use crate::rules;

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
/// The `Resolve<Attack>` event still carries the declaring player in `player` because the pipeline
/// re-checks 508.1a's control restriction on it; this rule resolves the `DefendingPlayer` marker
/// and writes the attacked player on `Did<Attack>` (read by 508.3a triggers) and on `Attacking`.
/// The marker lookup mirrors `mtds/rules/resolve.rs`: 506.2/507.1 guarantee a defender before
/// declare attackers, so a missing marker is not a game state and no event is announced.
pub fn r508_1k_becomes_attacking(
    mut declared: MessageReader<Resolve<events::Attack>>,
    mut did_declare: MessageWriter<Did<events::Attack>>,
    mut commands: Commands,
    answers: rules::Rules,
) {
    let defending = answers
        .entities
        .iter()
        .find(|entity| entity.get::<players::DefendingPlayer>().is_some())
        .map(|entity| players::PlayerId(entity.id()));
    for declared in declared.read() {
        bevy::log::trace!(
            target: "verdigris::508.1k",
            attacker = ?declared.attacker,
            declaring = ?declared.player,
            ?defending,
            "naming the attacked player"
        );
        let Some(defending) = defending else {
            continue;
        };
        commands.entity(declared.attacker).insert(cards::Attacking(defending));
        did_declare.write(Did(events::Attack {
            attacker: declared.attacker,
            player: defending,
        }));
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

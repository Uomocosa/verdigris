use bevy::prelude::{Commands, MessageReader, MessageWriter};

use crate::Did;
use crate::Resolve;
use crate::cards;
use crate::events;

/// 508.1k Each chosen creature still controlled by the active player becomes an attacking creature.
/// It remains an attacking creature until it’s removed from combat or the combat phase ends,
/// whichever comes first. See rule 506.4.
pub fn r508_1k_becomes_attacking(
    mut declared: MessageReader<Resolve<events::Attack>>,
    mut did_declare: MessageWriter<Did<events::Attack>>,
    mut commands: Commands,
) {
    for declared in declared.read() {
        commands.entity(declared.attacker).insert(cards::Attacking(declared.player));
        did_declare.write(Did(events::Attack {
            attacker: declared.attacker,
            player: declared.player,
        }));
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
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

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.pass_priority()?;

        assert!(game.moved(forest).to(GRAVEYARD).of(p2));
        assert!(game.moved(bears_2).to(GRAVEYARD).of(p2));
        Ok(())
    }
}

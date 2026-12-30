use bevy::prelude::{MessageReader, MessageWriter};

use crate::Attempt;
use crate::Resolve;
use crate::events;
use magic_vocabulary::logic::event::Event;

/// 508.1f The active player taps the chosen creatures. Tapping a creature when it’s declared as
/// an attacker isn’t a cost; attacking simply causes creatures to become tapped.
///
/// # Notes
///
/// This runs on `Resolve<Attack>`, chained before 508.1k in the declare-attackers schedule
/// (`add_priority_action_systems.rs`), so the tap is announced between the 508.1a-e checks and
/// the creatures becoming attacking (508.1k). The seam between this system and 508.1k is where
/// the 508.1g-j cost step goes. Reading `Resolve<Attack>` also keeps creatures put onto the
/// battlefield attacking (508.4, through `BecomeAttacking`, which writes no `Attack`) out of
/// this step: their tapped state is the effect's own (702.49a ninjutsu, 702.116a myriad and
/// 702.181a mobilize all say tapped). Vigilance (702.20b) and any replacement still see the
/// tap through the normal `Tap` pipeline, with `cause` = `Attack::ID`.
pub fn r508_1f_tap_attackers(
    mut declared: MessageReader<Resolve<events::Attack>>,
    mut taps: MessageWriter<Attempt<events::Tap>>,
) {
    for declared in declared.read() {
        taps.write(Attempt(events::Tap {
            permanent: declared.attacker,
            cause: events::Attack::ID,
        }));
    }
}

#[cfg(test)]
mod tests {
    use crate::Attempt;
    use crate::BATTLEFIELD;
    use crate::events;
    use crate::testing::*;
    use crate::turns;
    use magic_vocabulary::logic::event::Event;

    #[test]
    fn vigilance_creature_does_not_tap_to_attack() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([FELIDAR_SOVEREIGN]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [sovereign] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FELIDAR_SOVEREIGN)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([sovereign]),
        ])?;

        assert!(game.is_attacking(sovereign));
        assert!(!game.is_tapped(sovereign));
        game.app.world_mut().write_message(Attempt(events::Tap {
            permanent: *sovereign,
            cause: events::Cast::ID,
        }));
        game.app.update();
        assert!(game.is_tapped(sovereign));
        Ok(())
    }
}

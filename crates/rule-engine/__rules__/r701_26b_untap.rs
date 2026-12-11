use crate::events;
use bevy::prelude::{Commands, MessageReader, MessageWriter, Query, With};

use crate::Did;
use crate::Resolve;
use crate::cards;

/// 701.26b To untap a permanent, rotate it back to the upright position from a sideways position.
/// Only tapped permanents can be untapped.
///
/// # Notes
///
/// The `{Q}` of an activation cost is paid directly by `r602_2_activate_ability` (and `{T}`
/// directly by `r605_3a`) instead of going through this pipeline. The resolver is registered once,
/// after `RuleSet::StepStarted`, so the untap step's `Attempt` and a resolving spell's `Attempt`
/// both reach the same reader and produce exactly one `Did<Untap>` each. 701.26b says "To untap a
/// permanent, rotate it back to the upright position from a sideways position. Only tapped
/// permanents can be untapped." Paying an untap cost is still an untap, so a "whenever ... becomes
/// untapped" trigger does not fire for those costs today.
pub fn r701_26b_untap(
    mut untaps: MessageReader<Resolve<events::Untap>>,
    mut did_untaps: MessageWriter<Did<events::Untap>>,
    mut commands: Commands,
    tapped: Query<(), With<cards::Tapped>>,
) {
    for untap in untaps.read() {
        bevy::log::trace!(
            target: "verdigris::701.26b",
            permanent = ?untap.permanent,
            cause = ?untap.cause,
            "untap resolved"
        );
        if tapped.get(untap.permanent).is_ok() {
            commands.entity(untap.permanent).remove::<cards::Tapped>();
            bevy::log::trace!(
                target: "verdigris::701.26b",
                permanent = ?untap.permanent,
                "untap did written"
            );
            did_untaps.write(Did(**untap));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn a_permanent_that_skips_untap_stays_tapped() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1,
            P2.battlefield_tapped([GRIZZLY_BEARS, TEST_FROZEN_RELIC]),
        ]);
        let [relic] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(TEST_FROZEN_RELIC)?;
        let [p2_bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p2.pass_to(turns::Step::Upkeep)])?;

        assert!(game.is_tapped(relic));
        assert!(!game.is_tapped(p2_bears));
        Ok(())
    }
}

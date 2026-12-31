use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Entity, MessageWriter, Query, With};

use crate::Attempt;
use crate::GameToBeDeleted;
use crate::cards;
use crate::events;
use crate::rules;
use crate::turns;
use crate::turns::traits::step_begins_ext::StepBeginsExt;

const CAUSE: rules::EventId = rules::EventId("502.3/untap-step");

/// 502.3. Third, the active player determines which permanents they control will untap. Then they
/// untap them all simultaneously. This turn-based action doesn’t use the stack. Normally, all of
/// a player’s permanents untap, but effects can keep one or more of a player’s permanents from
/// untapping.
pub fn r502_3_untap() -> ScheduleConfigs<ScheduleSystem> {
    untap.run_if(turns::Step::Untap.begins())
}

fn untap(
    mut untaps: MessageWriter<Attempt<events::Untap>>,
    game: GameToBeDeleted,
    tapped: Query<(Entity, &cards::Controller), With<cards::Tapped>>,
    phased_out: Query<(), With<cards::PhasedOut>>,
) {
    let Some(active_player) = game.active_player() else {
        return;
    };
    for (entity, controller) in &tapped {
        if phased_out.contains(entity) {
            continue;
        }
        if **controller == active_player.id {
            untaps.write(Attempt(events::Untap {
                permanent: entity,
                cause: CAUSE,
            }));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::events;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn untap_step_advances_to_upkeep() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield_tapped([GRIZZLY_BEARS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);

        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p2.pass_to(turns::Step::Upkeep)])?;

        assert_eq!(game.turn().step, turns::Step::Upkeep);
        Ok(())
    }

    #[test]
    fn the_untap_step_untaps_the_active_players_permanents_only() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield_tapped([GRIZZLY_BEARS]),
            P2.battlefield_tapped([GRIZZLY_BEARS]),
        ]);
        let [p1_bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [p2_bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p2.pass_to(turns::Step::Upkeep)])?;

        assert!(!game.is_tapped(p2_bears));
        assert!(game.is_tapped(p1_bears));
        let untaps = game
            .did_rows::<events::Untap>()
            .iter()
            .filter(|row| {
                row.arg == *events::Untap::PERMANENT
                    && row.value == frogmyr::Value::Entity((*p2_bears).to_bits())
            })
            .count();
        assert_eq!(untaps, 1, "one untap event for the active player's bear");
        Ok(())
    }
}

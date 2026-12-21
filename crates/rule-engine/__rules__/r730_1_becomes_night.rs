use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{MessageReader, MessageWriter, ResMut};

use crate::Attempt;
use crate::Did;
use crate::Resolve;
use crate::events;
use crate::turns;

/// 730.1. Day and night are designations that the game itself can have. The game starts with
/// neither designation. “It becomes day” and “it becomes night” refer to the game gaining the
/// day or night designation. It can become day or night through the daybound and nightbound
/// keyword abilities (see rule 702.145). Other effects can also make it day or night. Once it
/// has become day or night, the game will have exactly one of those designations from that
/// point forward.
///
/// # See also
///
/// 730.1a The phrases “day becomes night” and “night becomes day” refer to the game losing the
/// first designation and gaining the second one.
///
/// # Notes
///
/// This system is the only writer of the game’s night designation: 502.2 and 702.145g announce
/// `Attempt<BecomesNight>`, the pipeline resolves it, and this system performs it. Effects that
/// make it night (730.1, “Other effects can also make it night”) have no card yet, so no
/// effect announces this event.
pub fn r730_1_becomes_night() -> ScheduleConfigs<ScheduleSystem> {
    Attempt::<events::BecomesNight>::resolved_by(becomes_night).chain()
}

fn becomes_night(
    mut becoming: MessageReader<Resolve<events::BecomesNight>>,
    mut did: MessageWriter<Did<events::BecomesNight>>,
    mut day_night: ResMut<turns::DayNight>,
) {
    for event in becoming.read() {
        if *day_night == turns::DayNight::Night {
            bevy::log::trace!(
                target: "verdigris::730.1",
                cause = ?event.cause,
                "already night: the game cannot become night again"
            );
            continue;
        }
        bevy::log::trace!(
            target: "verdigris::730.1",
            cause = ?event.cause,
            "it becomes night"
        );
        *day_night = turns::DayNight::Night;
        did.write(Did(**event));
    }
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn becoming_night_is_one_did_event() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([TAVERN_RUFFIAN]), P2]);
        game.pass_priority()?;
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p2.pass_to(turns::Step::Upkeep)])?;
        assert_eq!(
            game.did_rows::<events::BecomesNight>().len(),
            1,
            "730.1: one “it becomes night”"
        );
        Ok(())
    }
}

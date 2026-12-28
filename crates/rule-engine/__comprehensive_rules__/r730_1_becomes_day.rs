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
/// This system is the only writer of the game’s day designation: 502.2 and 702.145d announce
/// `Attempt<BecomesDay>`, the pipeline resolves it, and this system performs it. Effects that
/// make it day (730.1, “Other effects can also make it day or night”) have no card yet, so no
/// effect announces this event.
pub fn r730_1_becomes_day() -> ScheduleConfigs<ScheduleSystem> {
    Attempt::<events::BecomesDay>::resolved_by(becomes_day).chain()
}

fn becomes_day(
    mut becoming: MessageReader<Resolve<events::BecomesDay>>,
    mut did: MessageWriter<Did<events::BecomesDay>>,
    mut day_night: ResMut<turns::DayNight>,
) {
    for event in becoming.read() {
        if *day_night == turns::DayNight::Day {
            bevy::log::trace!(
                target: "verdigris::730.1",
                cause = ?event.cause,
                "already day: the game cannot become day again"
            );
            continue;
        }
        bevy::log::trace!(
            target: "verdigris::730.1",
            cause = ?event.cause,
            "it becomes day"
        );
        *day_night = turns::DayNight::Day;
        did.write(Did(**event));
    }
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::testing::*;

    #[test]
    fn becoming_day_is_one_did_event() -> TestResult {
        let (mut game, [_p1, _p2]) = MockGame::new([P1.battlefield([TAVERN_RUFFIAN]), P2]);
        game.pass_priority()?;
        assert_eq!(
            game.did_rows::<events::BecomesDay>().len(),
            1,
            "730.1: one “it becomes day”"
        );
        Ok(())
    }
}

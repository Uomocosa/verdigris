use bevy::prelude::{MessageWriter, Res};

use crate::Attempt;
use crate::events;
use crate::keywords;
use crate::players;
use crate::rules;
use crate::turns;

const CAUSE: rules::EventId = rules::EventId("702.145d/daybound");

/// 702.145d Any time a player controls a permanent with daybound, if it’s neither day nor night,
/// it becomes day.
///
/// # Notes
///
/// WHEN: this system runs in `SettleEvents`, in the settle pass that follows whatever put a
/// permanent with daybound on the battlefield, gave it daybound or changed who controls it —
/// the same settle slot as 702.131b’s ascend. `settle_events` runs to a fixpoint inside the
/// frame that performed the change, before the next player action is read and before any
/// player receives priority again, so a player can never act in between. It is not a
/// state-based action and nothing is put on the stack: it announces
/// `Attempt<BecomesDay>`, which 730.1 performs in the `StepStarted` set later in the same frame,
/// before the next frame reads any player action. 702.145g is checked in its own file; when both
/// a daybound and a nightbound permanent are present, this rule fires and 702.145g’s “there are
/// no permanents with daybound” is false.
pub fn r702_145d_daybound(
    mut becomes_day: MessageWriter<Attempt<events::BecomesDay>>,
    day_night: Res<turns::DayNight>,
    players: players::Players,
    answers: rules::Rules,
) {
    let day_night = day_night.into_inner();
    if *day_night != turns::DayNight::Neither {
        return;
    }
    let any_daybound = players
        .still_in_the_game()
        .into_iter()
        .any(|player| player.controls_a_permanent_with(keywords::daybound().id, &answers));
    bevy::log::trace!(
        target: "verdigris::702.145d",
        any_daybound,
        "daybound check while neither day nor night"
    );
    if any_daybound {
        becomes_day.write(Attempt(events::BecomesDay { cause: CAUSE }));
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn controlling_a_daybound_permanent_makes_it_day_while_neither() -> TestResult {
        let (mut game, [_p1, _p2]) = MockGame::new([P1.battlefield([TAVERN_RUFFIAN]), P2]);
        game.pass_priority()?;
        assert_eq!(
            game.day_night(),
            turns::DayNight::Day,
            "702.145d: any time a player controls a permanent with daybound"
        );
        Ok(())
    }

    #[test]
    fn without_a_daybound_or_nightbound_permanent_it_stays_neither() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1, P2]);
        game.pass_priority()?;
        assert_eq!(
            game.day_night(),
            turns::DayNight::Neither,
            "730.1: starts with neither"
        );
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p2.pass_to(turns::Step::Upkeep)])?;
        assert_eq!(
            game.day_night(),
            turns::DayNight::Neither,
            "730.2c: if it’s neither day nor night, this check doesn’t happen"
        );
        Ok(())
    }
}

use bevy::prelude::{MessageWriter, Res};

use crate::Attempt;
use crate::events;
use crate::keywords;
use crate::players;
use crate::rules;
use crate::turns;

const CAUSE: rules::EventId = rules::EventId("702.145g/nightbound");

/// 702.145g Any time a player controls a permanent with nightbound, if it’s neither day nor
/// night and there are no permanents with daybound on the battlefield, it becomes night.
///
/// # Notes
///
/// WHEN: this system runs in `SettleEvents`, in the settle pass that follows whatever put a
/// permanent with nightbound on the battlefield, gave it nightbound or changed who controls
/// it — the same settle slot as 702.145d and 702.131b’s ascend. `settle_events` runs to a
/// fixpoint inside the frame that performed the change, before the next player action is read
/// and before any player receives priority again, so a player can never act in between. It is
/// not a state-based action and nothing is put on the stack: it announces
/// `Attempt<BecomesNight>`, which 730.1 performs in the `StepStarted` set later in the same frame,
/// before the next frame reads any player action.
pub fn r702_145g_nightbound(
    mut becomes_night: MessageWriter<Attempt<events::BecomesNight>>,
    day_night: Res<turns::DayNight>,
    players: players::Players,
    answers: rules::Rules,
) {
    let day_night = day_night.into_inner();
    if *day_night != turns::DayNight::Neither {
        return;
    }
    let still_in_the_game = players.still_in_the_game();
    let any_nightbound = still_in_the_game
        .iter()
        .any(|player| player.controls_a_permanent_with(keywords::nightbound().id, &answers));
    let any_daybound = still_in_the_game
        .iter()
        .any(|player| player.controls_a_permanent_with(keywords::daybound().id, &answers));
    bevy::log::trace!(
        target: "verdigris::702.145g",
        any_nightbound,
        any_daybound,
        "nightbound check while neither day nor night"
    );
    if any_nightbound && !any_daybound {
        becomes_night.write(Attempt(events::BecomesNight { cause: CAUSE }));
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::*;
    use crate::turns;

    #[test]
    #[ignore = "needs entering transformed: nightbound is only on back faces (702.145e), and a back face up while the game is neither day nor night cannot arise through MockGame actions (730.1: once day or night, always exactly one; a front face up while neither becomes day under 702.145d first, and it can’t transform except due to nightbound); expected: 702.145g makes it night while neither and no daybound permanent is on the battlefield"]
    fn a_nightbound_permanent_makes_it_night_while_neither_and_no_daybound_exists() {
        let (mut game, [_p1, _p2]) = MockGame::new([P1.battlefield([TAVERN_RUFFIAN]), P2]);
        game.pass_priority().unwrap();
        assert_eq!(game.day_night(), turns::DayNight::Night);
    }
}

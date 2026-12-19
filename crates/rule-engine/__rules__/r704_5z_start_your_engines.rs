use bevy::prelude::{MessageWriter, Query};

use crate::Attempt;
use crate::events;
use crate::keywords;
use crate::players;
use crate::rules;

const CAUSE: rules::EventId = rules::EventId("704.5z/start-your-engines");

/// 704.5z If a player controls a permanent with start your engines! and that player has no speed,
/// that player’s speed becomes 1. See rule 702.179, “Start Your Engines!”
pub fn r704_5z_start_your_engines(
    mut speeds: MessageWriter<Attempt<events::IncreaseSpeed>>,
    players: players::Players,
    answers: rules::Rules,
    speeds_held: Query<&players::Speed>,
) {
    let players_starting: Vec<players::PlayerId> = players
        .still_in_the_game()
        .into_iter()
        .filter(|player| {
            player.controls_a_permanent_with(keywords::start_your_engines().id, &answers)
                && speeds_held.get(*player.id).is_err()
        })
        .map(|player| player.id)
        .collect();
    for player in players_starting {
        bevy::log::trace!(
            target: "verdigris::704.5z",
            ?player,
            "start your engines!: speed becomes 1"
        );
        speeds.write(Attempt(events::IncreaseSpeed {
            player,
            amount: 1,
            cause: CAUSE,
        }));
    }
}

#[cfg(test)]
mod tests {
    use crate::players;
    use crate::testing::*;

    #[test]
    fn controlling_a_start_your_engines_permanent_sets_speed_to_one() -> TestResult {
        let (mut game, [p1, p2, p3]) =
            MockGame::new([P1.battlefield([BURNOUT_BASHTRONAUT]), P2, P3]);
        game.pass_priority()?;
        assert_eq!(
            game.get::<players::Speed>(*p1).map(|speed| speed.value),
            Some(1)
        );
        assert_eq!(game.get::<players::Speed>(*p2), None);
        assert_eq!(game.get::<players::Speed>(*p3), None);
        Ok(())
    }
}

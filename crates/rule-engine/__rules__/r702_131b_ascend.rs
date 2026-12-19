use bevy::prelude::{MessageWriter, Query};

use crate::Attempt;
use crate::CITYS_BLESSING;
use crate::cards;
use crate::events;
use crate::keywords;
use crate::players;
use crate::rules;

/// 702.131b
///
/// Ascend on a permanent represents a static ability. It means “Any time you control ten
/// or more permanents and you don’t have the city’s blessing, you get the city’s blessing for the
/// rest of the game.”
///
/// # See also
///
/// 702.131c The city’s blessing is a designation that has no rules meaning other than to act as a
/// marker that other rules and effects can identify. Any number of players may have the city’s
/// blessing at the same time.
pub fn r702_131b_ascend(
    mut blessings: MessageWriter<Attempt<events::BecomeDesignation>>,
    players: players::Players,
    answers: rules::Rules,
    designated: Query<&cards::Designations>,
) {
    let players_with_ascend: Vec<players::PlayerView<'_, '_>> = players
        .still_in_the_game()
        .into_iter()
        .filter(|player| {
            player.permanent_count() >= 10
                && !designated.get(*player.id).is_ok_and(|held| held.contains(CITYS_BLESSING))
                && player.controls_a_permanent_with(keywords::ascend().id, &answers)
        })
        .collect();
    for player in players_with_ascend {
        bevy::log::trace!(
            target: "verdigris::702.131b",
            player = ?player.id,
            "ascend: permanent granting the city's blessing"
        );
        blessings.write(Attempt(events::BecomeDesignation {
            object: *player.id,
            designation: CITYS_BLESSING,
            cause: rules::EventId("702.131b/ascend"),
        }));
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::CITYS_BLESSING;
    use crate::cards;
    use crate::keywords;
    use crate::rules;
    use crate::testing::*;

    #[test]
    fn ten_permanents_with_ascend_give_the_citys_blessing_and_flying() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([
                SKYMARCHER_ASPIRANT,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
            ]),
            P2,
        ]);
        let [aspirant] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SKYMARCHER_ASPIRANT)?;
        game.pass_priority()?;
        assert!(
            game.get::<cards::Designations>(*p1).is_some_and(|held| held.contains(CITYS_BLESSING))
        );
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(
                    answers
                        .characteristics(*aspirant, false)
                        .keywords
                        .iter()
                        .any(|keyword| keyword.id == keywords::flying().id)
                );
            })
            .unwrap();
        Ok(())
    }
}

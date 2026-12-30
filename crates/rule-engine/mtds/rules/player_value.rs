use bevy::prelude::Entity;

use crate::counters;
use crate::players;
use crate::rules;
use crate::zones;

pub fn player_value(
    answers: &rules::Rules,
    quantity: rules::PlayerQuantity,
    subject: Entity,
    look_back: bool,
) -> Option<i32> {
    let entity = answers.entities.get(subject).ok()?;
    if entity.get::<players::Player>().is_none() {
        return match quantity {
            rules::PlayerQuantity::Counters(kind) => {
                let last_known = look_back
                    .then(|| {
                        entity
                            .get::<zones::LastKnown>()
                            .map(|last_known| last_known.counters.get(kind))
                    })
                    .flatten();
                let live = entity.get::<counters::Counters>().map(|held| held.get(kind));
                bevy::log::trace!(
                    target: "verdigris::608.2h",
                    ?subject,
                    ?kind,
                    look_back,
                    ?live,
                    ?last_known,
                    "counters answer read"
                );
                last_known.or(live).and_then(|value| i32::try_from(value).ok())
            }
            rules::PlayerQuantity::Life
            | rules::PlayerQuantity::CardsInHand
            | rules::PlayerQuantity::CardsInLibrary
            | rules::PlayerQuantity::Speed => None,
        };
    }
    match quantity {
        rules::PlayerQuantity::Life => entity.get::<players::Life>().map(|life| **life),
        rules::PlayerQuantity::Speed => Some(
            i32::try_from(entity.get::<players::Speed>().map_or(0, |speed| speed.value))
                .unwrap_or(0),
        ),
        rules::PlayerQuantity::Counters(kind) => {
            let counters = entity.get::<counters::Counters>().map_or(0, |held| held.get(kind));
            i32::try_from(counters).ok()
        }
        rules::PlayerQuantity::CardsInHand | rules::PlayerQuantity::CardsInLibrary => {
            let wanted = if quantity == rules::PlayerQuantity::CardsInHand {
                zones::ZoneName::Hand
            } else {
                zones::ZoneName::Library
            };
            let found = answers
                .in_zone
                .iter()
                .filter(|in_zone| {
                    answers.zones.get(***in_zone).is_ok_and(|(_, zone, owner)| {
                        *zone == wanted && owner.is_some_and(|owner| ***owner == subject)
                    })
                })
                .count();
            i32::try_from(found).ok()
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::HAND;
    use crate::PLUS_ONE_PLUS_ONE;
    use crate::rules;
    use crate::testing::*;

    use super::player_value;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.life(13).hand([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let player = *p1.id;
        let bears = *bears;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(
                    player_value(&answers, rules::PlayerQuantity::Life, player, false),
                    Some(13)
                );
                assert_eq!(
                    player_value(&answers, rules::PlayerQuantity::CardsInHand, player, false),
                    Some(1)
                );
                assert_eq!(
                    player_value(
                        &answers,
                        rules::PlayerQuantity::CardsInLibrary,
                        player,
                        false
                    ),
                    Some(12)
                );
                assert_eq!(
                    player_value(&answers, rules::PlayerQuantity::Speed, player, false),
                    Some(0)
                );
                assert_eq!(
                    player_value(
                        &answers,
                        rules::PlayerQuantity::Counters(PLUS_ONE_PLUS_ONE),
                        player,
                        false
                    ),
                    Some(0)
                );
                assert_eq!(
                    player_value(&answers, rules::PlayerQuantity::Life, bears, false),
                    None
                );
            })
            .unwrap();
        Ok(())
    }
}

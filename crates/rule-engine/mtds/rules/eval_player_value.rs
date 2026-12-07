use bevy::prelude::Entity;

use crate::counters;
use crate::players;
use crate::rules;
use crate::zones;

pub fn eval_player_value(
    answers: &rules::Rules,
    quantity: rules::PlayerQuantity,
    comparison: &rules::Comparison,
    viewpoint: Option<Entity>,
    look_back: bool,
) -> bool {
    viewpoint.is_some_and(|subject| {
        answers
            .entities
            .get(subject)
            .ok()
            .and_then(|entity| {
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
                            let live =
                                entity.get::<counters::Counters>().map(|held| held.get(kind));
                            bevy::log::trace!(
                                target: "verdigris::608.2h",
                                ?subject,
                                ?kind,
                                look_back,
                                ?live,
                                ?last_known,
                                "counters answer read"
                            );
                            last_known
                                .or(live)
                                .and_then(|value| i32::try_from(value).ok())
                                .map(|value| comparison.holds(value))
                        }
                        rules::PlayerQuantity::Life
                        | rules::PlayerQuantity::CardsInHand
                        | rules::PlayerQuantity::CardsInLibrary => None,
                    };
                }
                match quantity {
                    rules::PlayerQuantity::Life => {
                        entity.get::<players::Life>().map(|life| comparison.holds(**life))
                    }
                    rules::PlayerQuantity::Counters(kind) => {
                        let counters =
                            entity.get::<counters::Counters>().map_or(0, |held| held.get(kind));
                        i32::try_from(counters).ok().map(|value| comparison.holds(value))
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
                                    *zone == wanted
                                        && owner.is_some_and(|owner| ***owner == subject)
                                })
                            })
                            .count();
                        i32::try_from(found).ok().map(|value| comparison.holds(value))
                    }
                }
            })
            .is_some_and(|holds| holds)
    })
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::rules;
    use crate::testing::*;

    use super::eval_player_value;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(eval_player_value(
                    &answers,
                    rules::PlayerQuantity::Life,
                    &rules::Comparison::OrMore(20),
                    Some(*p1.id),
                    false,
                ));
                assert!(!eval_player_value(
                    &answers,
                    rules::PlayerQuantity::Life,
                    &rules::Comparison::OrMore(21),
                    Some(*p1.id),
                    false,
                ));
                assert!(eval_player_value(
                    &answers,
                    rules::PlayerQuantity::CardsInLibrary,
                    &rules::Comparison::OrMore(12),
                    Some(*p1.id),
                    false,
                ));
                assert!(!eval_player_value(
                    &answers,
                    rules::PlayerQuantity::CardsInHand,
                    &rules::Comparison::OrMore(1),
                    Some(*p1.id),
                    false,
                ));
                assert!(!eval_player_value(
                    &answers,
                    rules::PlayerQuantity::Life,
                    &rules::Comparison::OrMore(1),
                    Some(*bears),
                    false,
                ));
                assert!(!eval_player_value(
                    &answers,
                    rules::PlayerQuantity::Life,
                    &rules::Comparison::OrMore(1),
                    None,
                    false,
                ));
            })
            .unwrap();
        Ok(())
    }
}

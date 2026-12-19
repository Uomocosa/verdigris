use bevy::prelude::Entity;
use vocabulary::logic::event_args::EventArgs;
use vocabulary::terms;

use crate::counters;
use crate::players;
use crate::rules;
use crate::zones;

pub fn eval_player_value<E: EventArgs>(
    answers: &rules::Rules,
    quantity: rules::PlayerQuantity,
    comparison: &rules::Comparison,
    event: &E,
    viewpoint: Option<Entity>,
    look_back: bool,
) -> bool {
    let value_of = |quantity: rules::PlayerQuantity, subject: Entity| {
        answers.entities.get(subject).ok().and_then(|entity| {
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
                    let counters =
                        entity.get::<counters::Counters>().map_or(0, |held| held.get(kind));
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
        })
    };
    let Some(value) = viewpoint.and_then(|subject| value_of(quantity, subject)) else {
        #[rustfmt::skip]
        bevy::log::trace!(target: "verdigris::player-value", ?quantity, ?comparison, ?viewpoint, "player quantity has no value");
        return false;
    };
    #[rustfmt::skip]
    bevy::log::trace!(target: "verdigris::player-value", ?quantity, ?comparison, ?viewpoint, value, "player quantity answer read");
    match comparison {
        rules::Comparison::PlayerQuantity(_, of) => {
            let terms::Subject::One(reference) = of.player else {
                return false;
            };
            let other = match answers.resolve(reference, event) {
                Some(rules::ArgValue::Entity(entity)) => Some(entity),
                Some(rules::ArgValue::ObjectOrPlayer(found)) => Some(found.entity()),
                Some(rules::ArgValue::Player(player)) => Some(*player),
                Some(rules::ArgValue::Entities(entities)) => entities.first().copied(),
                Some(
                    rules::ArgValue::Amount(_)
                    | rules::ArgValue::Event(_)
                    | rules::ArgValue::Counter(_),
                )
                | None => None,
            };
            let threshold = other.and_then(|entity| value_of(of.quantity, entity));
            let holds =
                threshold.is_some_and(|threshold| comparison.holds_against(value, threshold));
            #[rustfmt::skip]
            bevy::log::trace!(target: "verdigris::player-value", ?comparison, ?viewpoint, ?reference, ?other, value, ?threshold, holds, "relative player quantity check");
            holds
        }
        fixed => fixed.holds(value),
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::events;
    use crate::rules;
    use crate::testing::*;

    use super::eval_player_value;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let event = events::AbilityContext {
            spell_or_ability: *bears,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(eval_player_value(
                    &answers,
                    rules::PlayerQuantity::Life,
                    &rules::Comparison::OrMore(20),
                    &event,
                    Some(*p1.id),
                    false,
                ));
                assert!(!eval_player_value(
                    &answers,
                    rules::PlayerQuantity::Life,
                    &rules::Comparison::OrMore(21),
                    &event,
                    Some(*p1.id),
                    false,
                ));
                assert!(eval_player_value(
                    &answers,
                    rules::PlayerQuantity::CardsInLibrary,
                    &rules::Comparison::OrMore(12),
                    &event,
                    Some(*p1.id),
                    false,
                ));
                assert!(!eval_player_value(
                    &answers,
                    rules::PlayerQuantity::CardsInHand,
                    &rules::Comparison::OrMore(1),
                    &event,
                    Some(*p1.id),
                    false,
                ));
                assert!(!eval_player_value(
                    &answers,
                    rules::PlayerQuantity::Life,
                    &rules::Comparison::OrMore(1),
                    &event,
                    Some(*bears),
                    false,
                ));
                assert!(!eval_player_value(
                    &answers,
                    rules::PlayerQuantity::Life,
                    &rules::Comparison::OrMore(1),
                    &event,
                    None,
                    false,
                ));
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn a_quantity_relative_to_an_event_player_uses_that_players_value() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2.life(10)]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let attack = events::Attack {
            attacker: *bears,
            player: p2.id,
        };
        let greater_than_attacked = rules::greater_than(rules::life().of(events::Attack::PLAYER));
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(eval_player_value(
                    &answers,
                    rules::PlayerQuantity::Life,
                    &greater_than_attacked,
                    &attack,
                    Some(*p1.id),
                    false,
                ));
                assert!(!eval_player_value(
                    &answers,
                    rules::PlayerQuantity::Life,
                    &greater_than_attacked,
                    &attack,
                    Some(*p2.id),
                    false,
                ));
            })
            .unwrap();
        Ok(())
    }
}

use bevy::prelude::Entity;

use crate::players;
use crate::rules;
use crate::zones;
use magic_vocabulary::logic::event_args::EventArgs;

pub fn eval_in_zone_of<E: EventArgs>(
    answers: &rules::Rules,
    zone: zones::ZoneName,
    set: rules::Players,
    event: &E,
    viewpoint: Option<Entity>,
) -> bool {
    let you =
        answers.resolve(rules::ArgRef::from(rules::YOU), event).and_then(|value| match value {
            rules::ArgValue::Player(player) => Some(player),
            _ => None,
        });
    let members = answers.players_in_game(set, you);
    viewpoint.is_some_and(|subject| {
        answers
            .entities
            .get(subject)
            .ok()
            .and_then(|entity| entity.get::<zones::InZone>())
            .is_some_and(|in_zone| {
                answers.zones.get(**in_zone).is_ok_and(|(_, found, owner)| {
                    *found == zone
                        && (matches!(zone, zones::ZoneName::Exile | zones::ZoneName::Stack)
                            || owner.is_some_and(|owner| {
                                members.contains(&players::PlayerId(***owner))
                            }))
                })
            })
    })
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::HAND;
    use crate::events;
    use crate::rules;
    use crate::testing::*;

    use super::eval_in_zone_of;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let context = events::AbilityContext {
            spell_or_ability: *p1,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(eval_in_zone_of(
                    &answers,
                    *HAND,
                    rules::Players::All,
                    &context,
                    Some(*bears),
                ));
                assert!(!eval_in_zone_of(
                    &answers,
                    *HAND,
                    rules::Players::Opponents,
                    &context,
                    Some(*bears),
                ));
            })
            .unwrap();
        Ok(())
    }
}

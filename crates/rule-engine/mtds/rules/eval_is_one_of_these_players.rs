use bevy::prelude::Entity;

use crate::players;
use crate::rules;
use magic_vocabulary::logic::event_args::EventArgs;

pub fn eval_is_one_of_these_players<E: EventArgs>(
    answers: &rules::Rules,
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
        answers.entities.get(subject).is_ok_and(|entity| {
            entity.get::<players::Player>().is_some()
                && members.contains(&players::PlayerId(subject))
        })
    })
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::events;
    use crate::rules;
    use crate::testing::*;

    use super::eval_is_one_of_these_players;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let context = events::AbilityContext {
            spell_or_ability: *bears,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(eval_is_one_of_these_players(
                    &answers,
                    rules::Players::You,
                    &context,
                    Some(*p1.id),
                ));
                assert!(!eval_is_one_of_these_players(
                    &answers,
                    rules::Players::You,
                    &context,
                    Some(*p2.id),
                ));
                assert!(eval_is_one_of_these_players(
                    &answers,
                    rules::Players::Opponents,
                    &context,
                    Some(*p2.id),
                ));
                assert!(!eval_is_one_of_these_players(
                    &answers,
                    rules::Players::All,
                    &context,
                    Some(*bears),
                ));
                assert!(!eval_is_one_of_these_players(
                    &answers,
                    rules::Players::All,
                    &context,
                    None
                ));
            })
            .unwrap();
        Ok(())
    }
}

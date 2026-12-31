use bevy::prelude::Entity;

use crate::game::Game;
use magic_vocabulary::terms;
use verdigris_plugin::PendingQuestion;
use verdigris_plugin::Waiting;

pub fn ask_one_of(
    game: &Game,
    id: terms::ChoiceId,
    player: terms::PlayerId,
    among: &[terms::PlayerId],
) -> Result<terms::PlayerId, Waiting> {
    if among.len() == 1
        && let Some(only) = among.first()
    {
        return Ok(*only);
    }
    let found = game
        .answers
        .iter()
        .find(|answer| {
            answer.id == id
                && u64::from(answer.player) == player.to_bits()
                && answer.among.len() == among.len()
                && answer.among.iter().all(|handle| {
                    among.iter().any(|candidate| candidate.to_bits() == u64::from(*handle))
                })
        })
        .and_then(|answer| answer.chosen.first().copied());
    found.map_or_else(
        || {
            Err(Waiting {
                questions: vec![PendingQuestion {
                    id,
                    player,
                    count: 1,
                    among: among.iter().map(|candidate| **candidate).collect(),
                }],
            })
        },
        |handle| Ok(terms::PlayerId(Entity::from_bits(u64::from(handle)))),
    )
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::game::Game;
    use magic_vocabulary::terms;
    use verdigris_plugin::GuestAnswer;

    use super::ask_one_of;

    #[test]
    fn test_usage() {
        let chooser = terms::PlayerId(Entity::from_bits(2));
        let opponents = vec![
            terms::PlayerId(Entity::from_bits(1)),
            terms::PlayerId(Entity::from_bits(3)),
        ];
        let mut game = Game::default();
        assert_eq!(
            ask_one_of(
                &game,
                terms::ChoiceId("test/choice"),
                chooser,
                &opponents[..1]
            ),
            Ok(opponents[0])
        );
        let waiting =
            ask_one_of(&game, terms::ChoiceId("test/choice"), chooser, &opponents).unwrap_err();
        assert_eq!(waiting.questions.len(), 1);
        assert_eq!(
            waiting.questions.first().map(|pending| pending.player),
            Some(chooser)
        );
        game.answers.push(GuestAnswer {
            id: terms::ChoiceId("test/choice"),
            player: 2,
            among: vec![1, 3],
            chosen: vec![3],
        });
        assert_eq!(
            ask_one_of(&game, terms::ChoiceId("test/choice"), chooser, &opponents),
            Ok(terms::PlayerId(Entity::from_bits(3)))
        );
    }
}

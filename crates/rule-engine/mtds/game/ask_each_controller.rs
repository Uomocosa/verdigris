use bevy::prelude::Entity;

use crate::Game;
use crate::StoredAnswer;
use crate::sdk;

pub fn ask_each_controller(
    game: &Game,
    question: &sdk::GroupsQuestion,
) -> Result<Vec<Entity>, sdk::Waiting> {
    let mut store = game.answers.single_inner().map_or_else(
        |_| Vec::new(),
        |store| {
            let mut inner = store.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            std::mem::take(&mut *inner)
        },
    );
    let answers = &mut store;
    let mut kept = Vec::new();
    let mut missing = Vec::new();
    let mut consumed: Vec<usize> = Vec::new();
    for group in &question.groups {
        let Some(first) = group.first().copied() else {
            continue;
        };
        let Ok((_, controller, _definition, _pt, _face_down)) = game.permanents.get(first) else {
            continue;
        };
        let controller = **controller;
        let found = answers.iter().position(|answer| {
            answer.player == controller
                && answer.among.len() == group.len()
                && answer.among.iter().all(|card| group.contains(card))
        });
        match found {
            Some(index) => {
                kept.push(answers.get(index).map_or(Entity::PLACEHOLDER, |answer| answer.chosen));
                consumed.push(index);
            }
            None => missing.push(sdk::PendingQuestion {
                player: controller,
                count: question.count,
                among: group.clone(),
            }),
        }
    }
    let result = if missing.is_empty() {
        *answers = answers
            .iter()
            .enumerate()
            .filter(|(index, _)| !consumed.contains(index))
            .map(|(_, answer)| StoredAnswer {
                player: answer.player,
                among: answer.among.clone(),
                chosen: answer.chosen,
            })
            .collect();
        Ok(kept)
    } else {
        Err(sdk::Waiting { questions: missing })
    };
    if let Ok(store_entity) = game.answers.single_inner() {
        let mut inner = store_entity.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        *inner = store;
    }
    result
}

#[cfg(test)]
mod tests {
    use crate::Game;
    use crate::sdk;
    use crate::sdk::traits::same_name::SameName;
    use crate::testing::*;
    use bevy::ecs::system::RunSystemOnce;

    use super::ask_each_controller;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([
            P1.battlefield([ISAMARU_HOUND_OF_KONDA, ISAMARU_HOUND_OF_KONDA]),
            P2,
        ]);
        game.play([p1.pass_priority()])?;
        game.app
            .world_mut()
            .run_system_once(move |game: Game| {
                let copies = game.all(
                    vocabulary::card_text::permanent()
                        & vocabulary::logic::Filter::supertype(vocabulary::LEGENDARY),
                );
                let groups = copies.with_the_same_name_and_controller(&game);
                let waiting =
                    ask_each_controller(&game, &sdk::Question::choose(1).from_each(&groups))
                        .err()
                        .map_or(0, |waiting| (*waiting).len());
                assert_eq!(waiting, 1, "one group, unanswered");
            })
            .unwrap();
        Ok(())
    }
}

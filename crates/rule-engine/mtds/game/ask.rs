use bevy::prelude::Entity;

use magic_vocabulary::logic::Question;
use magic_vocabulary::terms::Card;

use crate::Game;
use crate::StoredAnswer;
use crate::sdk;

pub fn ask(game: &Game, question: &Question) -> Result<Vec<Card>, sdk::Waiting> {
    let mut store = game.answers.single_inner().map_or_else(
        |_| Vec::new(),
        |store| {
            let mut inner = store.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            std::mem::take(&mut *inner)
        },
    );
    let answers = &mut store;
    let mut kept: Vec<Card> = Vec::new();
    let mut missing = Vec::new();
    let mut consumed: Vec<usize> = Vec::new();
    for group in &question.groups {
        let Some(first) = group.first() else {
            continue;
        };
        if group.len() == 1 {
            kept.push(first.clone());
            continue;
        }
        let controller = first.controller();
        let among: Vec<Entity> = group.iter().map(|card| card.entity).collect();
        let found = answers.iter().position(|answer| {
            answer.player == controller
                && answer.among.len() == among.len()
                && answer.among.iter().all(|card| among.contains(card))
        });
        match found {
            Some(index) => {
                let chosen = answers.get(index).map_or(Entity::PLACEHOLDER, |answer| answer.chosen);
                if let Some(card) = group.iter().find(|card| card.entity == chosen) {
                    kept.push(card.clone());
                }
                consumed.push(index);
            }
            None => missing.push(sdk::PendingQuestion {
                player: controller,
                count: question.count,
                among,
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
    use bevy::ecs::system::RunSystemOnce;

    use crate::Game;
    use crate::testing::*;
    use magic_vocabulary::CONTROLLER;
    use magic_vocabulary::logic::Groups;

    use super::ask;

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
                    magic_vocabulary::card_text::permanent()
                        & magic_vocabulary::card_text::supertype(magic_vocabulary::LEGENDARY),
                );
                let groups = copies
                    .group_by(|a, b| a.name() == b.name() && a.controller() == b.controller());
                let waiting = ask(&game, &CONTROLLER.choose(1, &groups))
                    .err()
                    .map_or(0, |waiting| (*waiting).len());
                assert_eq!(waiting, 1, "one group of two, unanswered");
                let mut single_groups = Vec::new();
                if let Some(card) = groups.first().and_then(|group| group.first()) {
                    single_groups.push(vec![card.clone()]);
                }
                let kept = ask(
                    &game,
                    &CONTROLLER.choose(
                        1,
                        &Groups {
                            groups: single_groups,
                        },
                    ),
                )
                .unwrap_or_default();
                assert_eq!(
                    kept.len(),
                    1,
                    "a group of one asks nothing and keeps its card"
                );
            })
            .unwrap();
        Ok(())
    }
}

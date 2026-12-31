use bevy::prelude::Entity;

use crate::game::Game;
use magic_vocabulary::logic;
use magic_vocabulary::terms;
use verdigris_plugin::{GuestAnswer, PendingQuestion, Waiting};

pub trait AskQuestion {
    type Answer;

    fn ask(self, game: &Game) -> Result<Self::Answer, Waiting>;
}

impl AskQuestion for &logic::Question {
    type Answer = Vec<terms::Card>;

    fn ask(self, game: &Game) -> Result<Self::Answer, Waiting> {
        let mut kept: Vec<terms::Card> = Vec::new();
        let mut missing = Vec::new();
        for group in &self.groups {
            let Some(first) = group.first() else {
                continue;
            };
            if group.len() == 1 {
                kept.push(first.clone());
                continue;
            }
            let controller = first.controller();
            let found = game.answers.iter().find(|answer| {
                answer.id == self.id
                    && u64::from(answer.player) == controller.to_bits()
                    && answer.among.len() == group.len()
                    && answer.among.iter().all(|handle| {
                        group.iter().any(|card| card.entity.to_bits() == u64::from(*handle))
                    })
            });
            match found {
                Some(answer) => {
                    if let Some(card) = answer.chosen.first().and_then(|handle| {
                        group
                            .iter()
                            .find(|card| card.entity.to_bits() == u64::from(*handle))
                            .cloned()
                    }) {
                        kept.push(card);
                    }
                }
                None => missing.push(PendingQuestion {
                    id: self.id,
                    player: controller,
                    count: self.count,
                    among: group.iter().map(|card| card.entity).collect(),
                }),
            }
        }
        if missing.is_empty() {
            Ok(kept)
        } else {
            Err(Waiting { questions: missing })
        }
    }
}

impl AskQuestion for logic::PlayerQuestion {
    type Answer = Option<terms::PlayerId>;

    fn ask(self, game: &Game) -> Result<Self::Answer, Waiting> {
        let Some(chooser) = self.chooser else {
            return Ok(None);
        };
        let in_game: Vec<terms::PlayerId> = game
            .players
            .iter()
            .map(|snapshot| terms::PlayerId(Entity::from_bits(u64::from(snapshot.handle))))
            .collect();
        let candidates = self.pool.resolve(Some(chooser), &in_game);
        if candidates.is_empty() {
            return Ok(None);
        }
        if candidates.len() == 1 {
            return Ok(candidates.first().copied());
        }
        let id = self.id.or(game.rule_id).unwrap_or(terms::ChoiceId("test/no-rule"));
        let found = game
            .answers
            .iter()
            .find(|answer: &&GuestAnswer| {
                answer.id == id
                    && u64::from(answer.player) == chooser.to_bits()
                    && answer.among.len() == candidates.len()
                    && answer.among.iter().all(|handle| {
                        candidates.iter().any(|candidate| candidate.to_bits() == u64::from(*handle))
                    })
            })
            .and_then(|answer| answer.chosen.first().copied());
        found.map_or_else(
            || {
                Err(Waiting {
                    questions: vec![PendingQuestion {
                        id,
                        player: chooser,
                        count: self.count,
                        among: candidates.iter().map(|candidate| **candidate).collect(),
                    }],
                })
            },
            |handle| Ok(Some(terms::PlayerId(Entity::from_bits(u64::from(handle))))),
        )
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use verdigris_plugin::GuestAnswer;

    use crate::basic::structs::{Permanent, PlayerSnapshot};
    use crate::game::Game;
    use magic_vocabulary::CONTROLLER;
    use magic_vocabulary::logic::{Choose, Groups, Players};
    use magic_vocabulary::prelude::{LEGENDARY, permanent};
    use magic_vocabulary::terms::{CardName, CardType, ChoiceId, PlayerId, Supertype};

    use super::AskQuestion;

    #[test]
    fn test_usage() {
        let isamaru = |handle: u32| Permanent {
            handle,
            names: vec![CardName::from("Isamaru, Hound of Konda")],
            controller: 1,
            owner: 1,
            face_down: false,
            types: vec![CardType::Creature],
            supertypes: vec![Supertype::Legendary],
            subtypes: Vec::new(),
            colors: Vec::new(),
            keywords: Vec::new(),
            power: Some(2),
            toughness: Some(2),
            world_since: None,
        };
        let mut game = Game {
            players: vec![
                PlayerSnapshot {
                    handle: 1,
                    life: 20,
                },
                PlayerSnapshot {
                    handle: 2,
                    life: 20,
                },
                PlayerSnapshot {
                    handle: 3,
                    life: 20,
                },
            ],
            permanents: vec![isamaru(10), isamaru(11)],
            rule_id: Some(ChoiceId("507.1")),
            ..Game::default()
        };
        let copies = game.all(permanent() & LEGENDARY);
        let question = CONTROLLER.choose(
            1,
            &Groups {
                groups: vec![copies.cards],
            },
        );
        let waiting = (&question).ask(&game).unwrap_err();
        assert_eq!(waiting.questions.len(), 1);
        assert_eq!(
            waiting.questions.first().map(|pending| pending.id),
            Some(ChoiceId("704.5j"))
        );
        game.answers.push(GuestAnswer {
            id: ChoiceId("704.5j"),
            player: 1,
            among: vec![10, 11],
            chosen: vec![10],
        });
        let kept = (&question).ask(&game).unwrap();
        assert_eq!(
            kept.first().map(|card| card.entity),
            Some(Entity::from_bits(10))
        );
    }

    #[test]
    fn a_player_question_is_answered_by_the_matching_answer() {
        let mut game = Game {
            players: vec![
                PlayerSnapshot {
                    handle: 1,
                    life: 20,
                },
                PlayerSnapshot {
                    handle: 2,
                    life: 20,
                },
                PlayerSnapshot {
                    handle: 3,
                    life: 20,
                },
            ],
            rule_id: Some(ChoiceId("507.1")),
            ..Game::default()
        };
        let chooser = PlayerId(Entity::from_bits(1));
        let player_question = chooser.choose(1, Players::Opponents);
        let waiting = player_question.clone().ask(&game).unwrap_err();
        assert_eq!(waiting.questions.len(), 1);
        assert_eq!(
            waiting.questions.first().map(|pending| pending.id),
            Some(ChoiceId("507.1"))
        );
        assert_eq!(
            waiting.questions.first().map(|pending| pending.player),
            Some(chooser)
        );
        game.answers.push(GuestAnswer {
            id: ChoiceId("507.1"),
            player: 1,
            among: vec![2, 3],
            chosen: vec![3],
        });
        assert_eq!(
            player_question.ask(&game),
            Ok(Some(PlayerId(Entity::from_bits(3))))
        );
        let nobody: Option<PlayerId> = None;
        assert_eq!(
            nobody.choose(1, Players::Opponents).ask(&game),
            Ok(None),
            "nobody to ask: nothing is asked"
        );
        let two_player_game = Game {
            players: vec![
                PlayerSnapshot {
                    handle: 1,
                    life: 20,
                },
                PlayerSnapshot {
                    handle: 2,
                    life: 20,
                },
            ],
            rule_id: Some(ChoiceId("507.1")),
            ..Game::default()
        };
        assert_eq!(
            chooser.choose(1, Players::Opponents).ask(&two_player_game),
            Ok(Some(PlayerId(Entity::from_bits(2)))),
            "only one possible answer: it is not asked"
        );
    }
}

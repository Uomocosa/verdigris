use bevy::prelude::{Entity, Local, MessageReader};
use vocabulary::terms::ChoiceId;

use crate::actions;
use crate::rules;
use crate::sdk::{Actor, Answer, CardId, PlayerId, StateBasedRule, ViewSource, Waiting};

pub fn run_state_based(
    rule: StateBasedRule,
    choice_id: ChoiceId,
    cause: rules::EventId,
    mut answers: MessageReader<actions::Answered>,
    source: &ViewSource,
    mut actor: Actor,
    mut stored: Local<Vec<Answer>>,
    mut asked: Local<Vec<Waiting>>,
) {
    let same_cards = |left: &[CardId], right: &[CardId]| {
        let mut left: Vec<CardId> = left.to_vec();
        let mut right: Vec<CardId> = right.to_vec();
        left.sort_unstable();
        right.sort_unstable();
        left == right
    };
    let same_question = |waiting: &Waiting, answer: &Answer| {
        waiting.player == answer.player && same_cards(&waiting.among, &answer.among)
    };
    let same_waiting = |left: &Waiting, right: &Waiting| {
        left.player == right.player
            && left.count == right.count
            && same_cards(&left.among, &right.among)
    };
    for answered in answers.read() {
        let actions::Choice::Pick(choice) = &answered.choice else {
            continue;
        };
        if choice.id != choice_id {
            continue;
        }
        let actions::Action::Choose(chosen) = &answered.answer else {
            continue;
        };
        let Some(chosen) = chosen.first().copied() else {
            continue;
        };
        let answer = Answer {
            player: PlayerId(choice.player.to_bits()),
            among: choice
                .fixed()
                .into_iter()
                .flatten()
                .map(|card: &Entity| CardId(card.to_bits()))
                .collect(),
            chosen: CardId(chosen.to_bits()),
        };
        asked.retain(|waiting| !same_question(waiting, &answer));
        stored.push(answer);
    }
    let view = source.snapshot(stored.clone());
    let controllers = view.controllers();
    for player in controllers {
        match rule(&view, player) {
            Ok(outcome) => {
                let performed_anything = !outcome.is_empty();
                actor.execute(&outcome, cause);
                if performed_anything {
                    **actor.performed = true;
                }
                stored.retain(|answer| answer.player != player);
                asked.retain(|waiting| waiting.player != player);
            }
            Err(waiting) => {
                if !asked.iter().any(|already| same_waiting(already, &waiting)) {
                    actor.ask(&waiting, choice_id);
                    asked.push(waiting);
                }
            }
        }
    }
}

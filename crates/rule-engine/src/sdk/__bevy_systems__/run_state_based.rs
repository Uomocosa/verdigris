use bevy::prelude::{Entity, Local, MessageReader};
use vocabulary::terms::ChoiceId;

use crate::actions;
use crate::rules;
use crate::sdk::{Actor, Answer, CardId, PlayerId, StateBasedRule, ViewSource};

pub fn run_state_based(
    rule: StateBasedRule,
    choice_id: ChoiceId,
    cause: rules::EventId,
    mut answers: MessageReader<actions::Answered>,
    source: &ViewSource,
    mut actor: Actor,
    mut stored: Local<Vec<Answer>>,
) {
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
        stored.push(Answer {
            player: PlayerId(choice.player.to_bits()),
            among: choice
                .fixed()
                .into_iter()
                .flatten()
                .map(|card: &Entity| CardId(card.to_bits()))
                .collect(),
            chosen: CardId(chosen.to_bits()),
        });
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
            }
            Err(waiting) => {
                actor.ask(&waiting, choice_id);
            }
        }
    }
}

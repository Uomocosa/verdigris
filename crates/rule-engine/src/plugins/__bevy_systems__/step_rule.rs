use std::collections::HashMap;

use bevy::prelude::{Entity, MessageReader, ParamSet};
use verdigris_plugin::GuestQuestion;

use crate::players;
use crate::plugins::{
    Actor, GameSnapshot, PendingQuestion, WasmRule, traits::into_outcome::IntoOutcome,
};
use crate::rules;
use crate::turns;

pub fn step_rule<F, Out>(
    mut rule: F,
    cause: &'static str,
    step: magic_vocabulary::logic::Step,
) -> impl FnMut(ParamSet<(GameSnapshot, Actor)>, MessageReader<turns::StepStarted>) + Send + 'static
where
    F: FnMut(&magic_engine::Game) -> Out + Send + 'static,
    Out: IntoOutcome + Send + Sync + 'static,
{
    let mut by_entity: HashMap<Entity, u32> = HashMap::new();
    let mut by_handle: HashMap<u32, Entity> = HashMap::new();
    let mut next_handle = 1_u32;
    let mut asked: Vec<PendingQuestion> = Vec::new();
    move |mut sets: ParamSet<(GameSnapshot, Actor)>,
          mut started: MessageReader<turns::StepStarted>| {
        let began = started.read().any(|started| **started == step);
        bevy::log::trace!(target: "verdigris::step_rule", cause, began, asked = asked.len(), "step rule gate");
        if !began {
            if asked.is_empty() {
                return;
            }
            let answers = sets.p0().answers();
            let answered = asked.iter().any(|question| {
                answers.iter().any(|answer| {
                    *question.player == *answer.player
                        && answer.among.len() == question.among.len()
                        && question.among.iter().all(|entity| answer.among.contains(entity))
                })
            });
            if !answered {
                return;
            }
        }
        let mut handle_for = |entity: Entity| {
            if let Some(handle) = by_entity.get(&entity) {
                return *handle;
            }
            let handle = next_handle;
            next_handle = next_handle.saturating_add(1).max(1);
            by_entity.insert(entity, handle);
            by_handle.insert(handle, entity);
            handle
        };
        let mut game = sets.p0().fill(&mut handle_for);
        game.rule_id = Some(magic_vocabulary::terms::ChoiceId(cause));
        let (outcome, questions) = rule(&game).into_outcome();
        bevy::log::trace!(target: "verdigris::step_rule", cause, actions = outcome.len(), questions = questions.len(), "step rule ran");
        let guest = WasmRule {
            id: String::from("native-game-rule"),
            module: None,
            fuel: 0,
            rule: String::new(),
            handle_by_player: by_entity
                .iter()
                .map(|(entity, handle)| (players::PlayerId(*entity), *handle))
                .collect(),
            player_by_handle: by_handle
                .iter()
                .map(|(handle, entity)| (*handle, players::PlayerId(*entity)))
                .collect(),
            next_handle,
            name_budget_left: 0,
            last_questions: Vec::new(),
            errors: Vec::new(),
        };
        let translated = match guest.translate_outcome(&outcome) {
            Ok(translated) => translated,
            Err(error) => {
                bevy::log::error!(target: "verdigris::plugin", "{cause} native game rule: {error}");
                return;
            }
        };
        let mut guest_questions = Vec::new();
        let mut fitting = true;
        for question in &questions {
            match (
                u32::try_from(question.player.to_bits()),
                question
                    .among
                    .iter()
                    .map(|entity| u32::try_from(entity.to_bits()))
                    .collect::<Result<Vec<u32>, _>>(),
            ) {
                (Ok(player), Ok(among)) => guest_questions.push(GuestQuestion {
                    id: question.id,
                    player,
                    count: question.count,
                    among,
                }),
                _ => fitting = false,
            }
        }
        if !fitting {
            bevy::log::error!(target: "verdigris::plugin", "{cause} native game rule: a question handle does not fit");
            return;
        }
        let translated_questions = match guest.translate_questions(guest_questions) {
            Ok(translated) => translated,
            Err(error) => {
                bevy::log::error!(target: "verdigris::plugin", "{cause} native game rule: {error}");
                return;
            }
        };
        if translated_questions.is_empty() && !asked.is_empty() {
            sets.p0().forget_asked(&asked);
        }
        asked.clone_from(&translated_questions);
        sets.p1().carry_outcome((translated, translated_questions), rules::EventId(cause));
    }
}

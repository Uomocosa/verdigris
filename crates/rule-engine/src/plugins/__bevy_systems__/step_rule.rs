use std::collections::HashMap;

use bevy::prelude::{MessageReader, ParamSet};

use crate::plugins::bevy_systems::run_game_rule::run_game_rule;
use crate::plugins::{Actor, GameRuleState, GameSnapshot, traits::into_outcome::IntoOutcome};
use crate::turns;

pub fn step_rule<F, Out>(
    mut rule: F,
    cause: &'static str,
    id: &'static str,
    step: magic_vocabulary::logic::Step,
) -> impl FnMut(ParamSet<(GameSnapshot, Actor)>, MessageReader<turns::StepStarted>) + Send + 'static
where
    F: FnMut(&magic_engine::Game) -> Out + Send + 'static,
    Out: IntoOutcome + Send + Sync + 'static,
{
    let mut state: GameRuleState = (HashMap::new(), HashMap::new(), 1, Vec::new());
    move |mut sets: ParamSet<(GameSnapshot, Actor)>,
          mut started: MessageReader<turns::StepStarted>| {
        let began = started.read().any(|started| **started == step);
        let (_, _, _, asked) = &state;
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
        let questions = run_game_rule(sets, &mut rule, &mut state, cause, id);
        bevy::log::trace!(target: "verdigris::step_rule", cause, questions = questions.len(), "step rule ran");
    }
}

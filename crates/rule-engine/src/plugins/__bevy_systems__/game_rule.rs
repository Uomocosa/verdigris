use std::collections::HashMap;

use bevy::prelude::ParamSet;

use crate::plugins::bevy_systems::run_game_rule::run_game_rule;
use crate::plugins::{Actor, GameRuleState, GameSnapshot, traits::into_outcome::IntoOutcome};

pub fn game_rule<F, Out>(
    mut rule: F,
    cause: &'static str,
    id: &'static str,
) -> impl FnMut(ParamSet<(GameSnapshot, Actor)>) + Send + 'static
where
    F: FnMut(&magic_engine::Game) -> Out + Send + 'static,
    Out: IntoOutcome + Send + Sync + 'static,
{
    let mut state: GameRuleState = (HashMap::new(), HashMap::new(), 1, Vec::new());
    move |sets: ParamSet<(GameSnapshot, Actor)>| {
        run_game_rule(sets, &mut rule, &mut state, cause, id);
    }
}

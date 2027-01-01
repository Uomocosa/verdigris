use std::collections::HashMap;

use bevy::prelude::{MessageReader, ParamSet};
use magic_vocabulary::logic::EventArgs;
use magic_vocabulary::logic::event::Event;

use crate::Resolve;
use crate::plugins::bevy_systems::handed_events::handed_events;
use crate::plugins::bevy_systems::run_game_rule::run_game_rule;
use crate::plugins::{
    Actor, GameRuleState, GameSnapshot, WasmRule, traits::into_outcome::IntoOutcome,
};

pub fn game_and_events_rule<E, F, Out>(
    mut rule: F,
    cause: &'static str,
    id: &'static str,
) -> impl FnMut(ParamSet<(GameSnapshot, Actor)>, MessageReader<Resolve<E>>) + Send + 'static
where
    E: Event + EventArgs + Clone + Send + Sync + 'static,
    F: FnMut(&magic_engine::Game, &verdigris_plugin::Events) -> Out + Send + 'static,
    Out: IntoOutcome + Send + Sync + 'static,
{
    let mut state: GameRuleState = (HashMap::new(), HashMap::new(), 1, Vec::new());
    move |sets: ParamSet<(GameSnapshot, Actor)>, mut resolves: MessageReader<Resolve<E>>| {
        let events: Vec<magic_vocabulary::logic::EventById> =
            resolves.read().map(|resolve| WasmRule::by_id(&**resolve)).collect();
        let events = verdigris_plugin::Events {
            events: handed_events(&events, &mut state),
        };
        let mut with_events = |game: &magic_engine::Game| rule(game, &events);
        run_game_rule(sets, &mut with_events, &mut state, cause, id);
    }
}

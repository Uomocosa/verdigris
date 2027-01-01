use std::collections::HashMap;

use bevy::prelude::{MessageReader, ParamSet};
use magic_vocabulary::logic::EventArgs;
use magic_vocabulary::logic::event::Event;

use crate::Resolve;
use crate::players;
use crate::plugins::bevy_systems::handed_events::handed_events;
use crate::plugins::bevy_systems::run_game_rule::run_game_rule;
use crate::plugins::{
    Actor, GameRuleState, GameSnapshot, WasmGuests, WasmRule, traits::into_outcome::IntoOutcome,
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
    let mut held: Vec<magic_vocabulary::logic::EventById> = Vec::new();
    move |mut sets: ParamSet<(GameSnapshot, Actor)>, mut resolves: MessageReader<Resolve<E>>| {
        let fresh: Vec<magic_vocabulary::logic::EventById> =
            resolves.read().map(|resolve| WasmRule::by_id(&**resolve)).collect();
        let had_fresh = !fresh.is_empty();
        held.extend(fresh);
        if held.is_empty() {
            return;
        }
        if !had_fresh {
            let (_, _, _, waiting) = &state;
            if !waiting.is_empty() && !WasmGuests::answered_or_left(waiting, &sets.p0()) {
                bevy::log::trace!(target: "verdigris::plugin", "{cause} native game-and-events rule waits for an answer; its events are held");
                return;
            }
        }
        let still_in_the_game: Vec<players::PlayerId> =
            sets.p0().players.still_in_the_game().iter().map(|view| view.id).collect();
        let events = verdigris_plugin::Events {
            events: handed_events(&held, &mut state),
        };
        let mut with_events = |game: &magic_engine::Game| rule(game, &events);
        let questions = run_game_rule(sets, &mut with_events, &mut state, cause, id);
        if questions.is_empty() {
            held.clear();
            return;
        }
        if questions.iter().all(|question| !still_in_the_game.contains(&question.player)) {
            bevy::log::trace!(target: "verdigris::plugin", "{cause} native game-and-events rule asked a player who left the game (800.4); its held events are dropped");
            let (_, _, _, asked) = &mut state;
            asked.clear();
            held.clear();
        }
    }
}

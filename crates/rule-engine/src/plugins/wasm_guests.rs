use atomic_delegate_macros::atomic_delegates;
use bevy::ecs::resource::Resource;
use derive_more::{Deref, DerefMut};
use std::collections::HashMap;

use crate::Resolve;
use crate::plugins;
use crate::turns;

#[derive(Resource, Default, Deref, DerefMut)]
pub struct WasmGuests {
    pub guests: HashMap<String, plugins::WasmRule>,
}

impl WasmGuests {
    pub(crate) fn system_for<E>(
        id: String,
    ) -> impl FnMut(
        bevy::prelude::MessageReader<Resolve<E>>,
        plugins::GameSnapshot,
        bevy::ecs::system::ResMut<Self>,
    ) -> plugins::CarriedOutcome
    where
        E: magic_vocabulary::logic::event::Event
            + magic_vocabulary::logic::EventArgs
            + Clone
            + Send
            + Sync
            + 'static,
    {
        move |mut resolves: bevy::prelude::MessageReader<Resolve<E>>,
              snapshot: plugins::GameSnapshot,
              mut guests: bevy::ecs::system::ResMut<Self>| {
            let events: Vec<magic_vocabulary::logic::EventById> =
                resolves.read().map(|resolve| plugins::WasmRule::by_id(&**resolve)).collect();
            if events.is_empty() {
                return (magic_vocabulary::logic::Outcome::nothing(), Vec::new());
            }
            Self::call_with_snapshot(&mut guests, &id, &events, &snapshot)
        }
    }

    pub(crate) fn game_system_for(
        id: String,
        moment: magic_vocabulary::terms::EventId,
    ) -> impl FnMut(plugins::GameSnapshot, bevy::ecs::system::ResMut<Self>) -> plugins::CarriedOutcome
    {
        move |snapshot: plugins::GameSnapshot, mut guests: bevy::ecs::system::ResMut<Self>| {
            let events = vec![magic_vocabulary::logic::EventById {
                id: moment,
                args: Vec::new(),
            }];
            Self::call_with_snapshot(&mut guests, &id, &events, &snapshot)
        }
    }

    pub(crate) fn step_system_for(
        id: String,
        moment: magic_vocabulary::terms::EventId,
        step: magic_vocabulary::logic::Step,
    ) -> impl FnMut(
        bevy::prelude::MessageReader<turns::StepStarted>,
        plugins::GameSnapshot,
        bevy::ecs::system::ResMut<Self>,
    ) -> plugins::CarriedOutcome {
        move |mut started: bevy::prelude::MessageReader<turns::StepStarted>,
              snapshot: plugins::GameSnapshot,
              mut guests: bevy::ecs::system::ResMut<Self>| {
            let began = started.read().any(|started| **started == step);
            if !began {
                let waiting: Vec<plugins::PendingQuestion> = guests
                    .guests
                    .get(&id)
                    .map_or_else(Vec::new, |guest| guest.last_questions.clone());
                if waiting.is_empty() {
                    return (magic_vocabulary::logic::Outcome::nothing(), Vec::new());
                }
                let answers = snapshot.answers();
                let answered = waiting.iter().any(|question| {
                    answers.iter().any(|answer| {
                        *question.player == *answer.player
                            && answer.among.len() == question.among.len()
                            && question.among.iter().all(|entity| answer.among.contains(entity))
                    })
                });
                if !answered {
                    return (magic_vocabulary::logic::Outcome::nothing(), Vec::new());
                }
            }
            let events = vec![magic_vocabulary::logic::EventById {
                id: moment,
                args: Vec::new(),
            }];
            Self::call_with_snapshot(&mut guests, &id, &events, &snapshot)
        }
    }

    pub(crate) fn life_system_for(
        id: String,
    ) -> impl FnMut(
        plugins::LifeLosses<'_, '_>,
        plugins::LifeGains<'_, '_>,
        plugins::GameSnapshot,
        bevy::ecs::system::ResMut<Self>,
    ) -> plugins::CarriedOutcome {
        move |mut losses: plugins::LifeLosses<'_, '_>,
              mut gains: plugins::LifeGains<'_, '_>,
              snapshot: plugins::GameSnapshot,
              mut guests: bevy::ecs::system::ResMut<Self>| {
            let mut events: Vec<magic_vocabulary::logic::EventById> =
                losses.read().map(|resolve| plugins::WasmRule::by_id(&**resolve)).collect();
            events.extend(gains.read().map(|resolve| plugins::WasmRule::by_id(&**resolve)));
            if events.is_empty() {
                return (magic_vocabulary::logic::Outcome::nothing(), Vec::new());
            }
            Self::call_with_snapshot(&mut guests, &id, &events, &snapshot)
        }
    }
}

#[rustfmt::skip]
impl WasmGuests {
    pub fn insert(&mut self, guest: plugins::WasmRule) { self.guests.insert(guest.id.clone(), guest); }
    pub fn errors_for(&self, id: &str) -> Vec<String> { self.guests.get(id).map_or_else(Vec::new, |guest| guest.errors.clone()) }
}

#[atomic_delegates]
impl WasmGuests {
    pub(crate) fn call_with_snapshot(
        guests: &mut Self,
        id: &str,
        events: &[magic_vocabulary::logic::EventById],
        snapshot: &plugins::GameSnapshot,
    ) -> plugins::CarriedOutcome {
    }
}

impl WasmGuests {
    pub(crate) fn call_game(
        guests: &mut Self,
        id: &str,
        events: &[magic_vocabulary::logic::EventById],
        game: magic_engine::Game,
    ) -> plugins::CarriedOutcome {
        let Some(guest) = guests.guests.get_mut(id) else {
            bevy::log::error!(target: "verdigris::plugin", "{id} wasm rule: no guest loaded");
            return (magic_vocabulary::logic::Outcome::nothing(), Vec::new());
        };
        match guest.run_events_game(events, game) {
            Ok(outcome) => outcome,
            Err(error) => {
                let named = format!("{id} wasm rule: {error}");
                bevy::log::error!(target: "verdigris::plugin", "{named}");
                if let Some(guest) = guests.guests.get_mut(id) {
                    guest.errors.push(named);
                }
                (magic_vocabulary::logic::Outcome::nothing(), Vec::new())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::WasmGuests;

    #[test]
    fn test_usage() {
        let mut guests = WasmGuests::default();
        assert_eq!(guests.errors_for("701.17a"), Vec::<String>::new());
        guests.insert(super::plugins::WasmRule::from_wasm_for_rule(
            "119.3",
            &[],
            10,
            0,
        ));
        assert_eq!(guests.errors_for("119.3").len(), 1);
        assert!(guests.errors_for("119.3").first().is_some_and(|error| error.contains("119.3")));
    }
}

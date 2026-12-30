use bevy::ecs::resource::Resource;
use derive_more::{Deref, DerefMut};
use std::collections::HashMap;

use crate::Resolve;
use crate::sdk;

#[derive(Resource, Default, Deref, DerefMut)]
pub struct WasmGuests {
    pub guests: HashMap<String, sdk::WasmRule>,
}

impl WasmGuests {
    pub(crate) fn system_for<E>(
        id: String,
    ) -> impl FnMut(
        bevy::prelude::MessageReader<Resolve<E>>,
        bevy::ecs::system::ResMut<Self>,
    ) -> sdk::CarriedOutcome
    where
        E: magic_vocabulary::logic::event::Event
            + magic_vocabulary::logic::EventArgs
            + Clone
            + Send
            + Sync
            + 'static,
    {
        move |mut resolves: bevy::prelude::MessageReader<Resolve<E>>,
              mut guests: bevy::ecs::system::ResMut<Self>| {
            let events: Vec<magic_vocabulary::logic::EventById> =
                resolves.read().map(|resolve| sdk::WasmRule::by_id(&**resolve)).collect();
            if events.is_empty() {
                return (magic_vocabulary::logic::Outcome::nothing(), Vec::new());
            }
            Self::call_events(&mut guests, &id, &events)
        }
    }

    pub(crate) fn life_system_for(
        id: String,
    ) -> impl FnMut(
        bevy::prelude::MessageReader<Resolve<magic_vocabulary::events::LoseLife>>,
        bevy::prelude::MessageReader<Resolve<magic_vocabulary::events::GainLife>>,
        bevy::ecs::system::ResMut<Self>,
    ) -> sdk::CarriedOutcome {
        move |mut losses: bevy::prelude::MessageReader<
            Resolve<magic_vocabulary::events::LoseLife>,
        >,
              mut gains: bevy::prelude::MessageReader<
            Resolve<magic_vocabulary::events::GainLife>,
        >,
              mut guests: bevy::ecs::system::ResMut<Self>| {
            let mut events: Vec<magic_vocabulary::logic::EventById> =
                losses.read().map(|resolve| sdk::WasmRule::by_id(&**resolve)).collect();
            events.extend(gains.read().map(|resolve| sdk::WasmRule::by_id(&**resolve)));
            if events.is_empty() {
                return (magic_vocabulary::logic::Outcome::nothing(), Vec::new());
            }
            Self::call_events(&mut guests, &id, &events)
        }
    }
}

#[rustfmt::skip]
impl WasmGuests {
    pub fn insert(&mut self, guest: sdk::WasmRule) { self.guests.insert(guest.id.clone(), guest); }
    pub fn errors_for(&self, id: &str) -> Vec<String> { self.guests.get(id).map_or_else(Vec::new, |guest| guest.errors.clone()) }
}

impl WasmGuests {
    pub(crate) fn call_events(
        guests: &mut Self,
        id: &str,
        events: &[magic_vocabulary::logic::EventById],
    ) -> sdk::CarriedOutcome {
        if events.is_empty() {
            return (magic_vocabulary::logic::Outcome::nothing(), Vec::new());
        }
        let Some(guest) = guests.guests.get_mut(id) else {
            bevy::log::error!(target: "verdigris::plugin", "{id} wasm rule: no guest loaded");
            return (magic_vocabulary::logic::Outcome::nothing(), Vec::new());
        };
        match guest.run_events(events) {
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
        guests.insert(super::sdk::WasmRule::from_wasm_for_rule(
            "119.3",
            &[],
            10,
            0,
        ));
        assert_eq!(guests.errors_for("119.3").len(), 1);
        assert!(guests.errors_for("119.3").first().is_some_and(|error| error.contains("119.3")));
    }
}

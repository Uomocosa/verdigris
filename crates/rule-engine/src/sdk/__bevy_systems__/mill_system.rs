use bevy::ecs::system::ResMut;
use bevy::prelude::MessageReader;
use magic_vocabulary::logic::Outcome;

use crate::Resolve;
use crate::events;
use crate::sdk;

#[must_use]
pub fn mill_system(
    mut mills: MessageReader<Resolve<events::Mill>>,
    snapshot: sdk::GameSnapshot,
    mut guests: ResMut<sdk::WasmGuests>,
) -> sdk::CarriedOutcome {
    let collected: Vec<magic_vocabulary::logic::EventById> =
        mills.read().map(|mill| sdk::WasmRule::by_id(&**mill)).collect();
    if collected.is_empty() {
        return (Outcome::nothing(), Vec::new());
    }
    sdk::WasmGuests::call_with_snapshot(&mut guests, "701.17a", &collected, &snapshot)
}

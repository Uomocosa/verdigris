use bevy::ecs::system::ResMut;
use bevy::prelude::MessageReader;
use magic_vocabulary::logic::Outcome;

use crate::Resolve;
use crate::events;
use crate::plugins;

#[must_use]
pub fn mill_system(
    mut mills: MessageReader<Resolve<events::Mill>>,
    snapshot: plugins::GameSnapshot,
    mut guests: ResMut<plugins::WasmGuests>,
) -> plugins::CarriedOutcome {
    let collected: Vec<magic_vocabulary::logic::EventById> =
        mills.read().map(|mill| plugins::WasmRule::by_id(&**mill)).collect();
    if collected.is_empty() {
        return (Outcome::nothing(), Vec::new());
    }
    plugins::WasmGuests::call_with_snapshot(&mut guests, "701.17a", &collected, &snapshot)
}

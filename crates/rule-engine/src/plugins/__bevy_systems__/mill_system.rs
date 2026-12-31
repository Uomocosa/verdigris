use bevy::ecs::system::ResMut;
use bevy::prelude::MessageReader;

use crate::Resolve;
use crate::events;
use crate::plugins;

pub fn mill_system() -> impl FnMut(
    MessageReader<Resolve<events::Mill>>,
    plugins::GameSnapshot,
    ResMut<plugins::WasmGuests>,
) -> plugins::CarriedOutcome
+ Send
+ 'static {
    let mut held: Vec<magic_vocabulary::logic::EventById> = Vec::new();
    let mut asked: Vec<plugins::PendingQuestion> = Vec::new();
    move |mut mills: MessageReader<Resolve<events::Mill>>,
          snapshot: plugins::GameSnapshot,
          mut guests: ResMut<plugins::WasmGuests>| {
        let fresh: Vec<magic_vocabulary::logic::EventById> =
            mills.read().map(|mill| plugins::WasmRule::by_id(&**mill)).collect();
        let had_fresh = !fresh.is_empty();
        held.extend(fresh);
        plugins::WasmGuests::call_held(
            &mut guests,
            "701.17a",
            &snapshot,
            &mut held,
            &mut asked,
            had_fresh,
        )
    }
}

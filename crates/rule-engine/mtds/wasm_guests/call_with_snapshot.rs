use crate::plugins::{CarriedOutcome, GameSnapshot, WasmGuests};

pub fn call_with_snapshot(
    guests: &mut WasmGuests,
    id: &str,
    events: &[magic_vocabulary::logic::EventById],
    snapshot: &GameSnapshot,
) -> CarriedOutcome {
    let asked_before =
        guests.guests.get(id).map_or_else(Vec::new, |guest| guest.last_questions.clone());
    let borrowed = matches!(id, "704.5a" | "704.5f");
    let game = if borrowed {
        magic_engine::Game::default()
    } else {
        let Some(guest) = guests.guests.get_mut(id) else {
            bevy::log::error!(target: "verdigris::plugin", "{id} wasm rule: no guest loaded");
            return (magic_vocabulary::logic::Outcome::nothing(), Vec::new());
        };
        let mut handle_for = |entity: bevy::prelude::Entity| guest.handle_for_entity(entity);
        snapshot.fill(
            &mut handle_for,
            magic_vocabulary::terms::ChoiceId(magic_vocabulary::datalog::Symbols::interned_name(
                id,
            )),
        )
    };
    let carried = WasmGuests::call_game(guests, id, events, game, borrowed.then_some(snapshot));
    let (outcome, questions) = carried;
    if questions.is_empty() && !asked_before.is_empty() {
        snapshot.forget_asked(&asked_before);
    }
    (outcome, questions)
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::App;

    use crate::plugins::{GameSnapshot, WasmGuests};

    use super::call_with_snapshot;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        app.init_resource::<WasmGuests>();
        app.world_mut()
            .run_system_once(
                |snapshot: GameSnapshot, mut guests: bevy::ecs::system::ResMut<WasmGuests>| {
                    let carried = call_with_snapshot(&mut guests, "119.3", &[], &snapshot);
                    assert!(carried.0.is_empty());
                    assert_eq!(snapshot.answers().len(), 0);
                },
            )
            .unwrap();
    }
}

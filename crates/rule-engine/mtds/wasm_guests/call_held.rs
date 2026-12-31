use magic_vocabulary::logic::EventById;

use crate::plugins::{CarriedOutcome, GameSnapshot, PendingQuestion, WasmGuests};

pub fn call_held(
    guests: &mut WasmGuests,
    id: &str,
    snapshot: &GameSnapshot,
    held: &mut Vec<EventById>,
    asked: &mut Vec<PendingQuestion>,
    had_fresh: bool,
) -> CarriedOutcome {
    if held.is_empty() {
        return (magic_vocabulary::logic::Outcome::nothing(), Vec::new());
    }
    if !had_fresh {
        let waiting: Vec<PendingQuestion> =
            guests.guests.get(id).map_or_else(Vec::new, |guest| guest.last_questions.clone());
        if !waiting.is_empty() && !WasmGuests::answered_or_left(&waiting, snapshot) {
            bevy::log::trace!(target: "verdigris::plugin", "performed-event wasm rule {id} waits for an answer; its events are held");
            return (magic_vocabulary::logic::Outcome::nothing(), waiting);
        }
    }
    let (outcome, questions) = WasmGuests::call_with_snapshot(guests, id, held, snapshot);
    asked.extend(questions.iter().cloned());
    if questions.is_empty() {
        snapshot.forget_asked(asked);
        asked.clear();
        held.clear();
        return (outcome, questions);
    }
    if questions.iter().all(|question| !snapshot.players.is_still_in_the_game(question.player)) {
        bevy::log::trace!(target: "verdigris::plugin", "performed-event wasm rule {id} asked a player who left the game (800.4); its held events are dropped");
        snapshot.forget_asked(asked);
        asked.clear();
        held.clear();
        return (magic_vocabulary::logic::Outcome::nothing(), Vec::new());
    }
    (outcome, questions)
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::{App, Entity};

    use crate::plugins::{GameSnapshot, WasmGuests};

    use super::call_held;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        app.init_resource::<WasmGuests>();
        app.world_mut()
            .run_system_once(
                |snapshot: GameSnapshot, mut guests: bevy::ecs::system::ResMut<WasmGuests>| {
                    let mut held = Vec::new();
                    let mut asked = Vec::new();
                    let carried = call_held(
                        &mut guests,
                        "119.3",
                        &snapshot,
                        &mut held,
                        &mut asked,
                        false,
                    );
                    assert!(carried.0.is_empty() && carried.1.is_empty());
                    held.push(magic_vocabulary::logic::EventById {
                        id: magic_vocabulary::terms::EventId("119.3/lose-life"),
                        args: Vec::new(),
                    });
                    let carried =
                        call_held(&mut guests, "119.3", &snapshot, &mut held, &mut asked, true);
                    assert!(carried.0.is_empty() && carried.1.is_empty());
                    assert!(
                        held.is_empty(),
                        "an unloaded guest ends the moment instead of holding it forever"
                    );
                    let _ = Entity::PLACEHOLDER;
                },
            )
            .unwrap();
    }
}

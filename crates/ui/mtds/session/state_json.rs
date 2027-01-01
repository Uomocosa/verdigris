use crate::Session;
use serde_json::{Value, json};

use crate::online;

pub fn state_json(session: &Session) -> Value {
    let seat = session.seat.unwrap_or(0);
    let opponent_seat = u32::from(seat == 0);
    let view = session.view.as_ref();
    let life_at = |life_seat: u32| {
        view.and_then(|current| {
            current.players.iter().find(|player| player.seat == life_seat).map(|player| player.life)
        })
    };
    let screen_name = match session.screen {
        online::Screen::Start => "start",
        online::Screen::Waiting => "waiting",
        online::Screen::Board => "board",
        online::Screen::Closed => "closed",
    };
    json!({
        "screen": screen_name,
        "revision": view.map(|current| current.revision),
        "turn": view.map(|current| current.turn_number),
        "step": view.map(|current| format!("{:?}", current.step)),
        "life": [life_at(0), life_at(1)],
        "life_you": life_at(seat),
        "life_opponent": life_at(opponent_seat),
        "active_seat": view.map(|current| current.active_seat),
        "priority_seat": view.and_then(|current| current.priority_seat),
        "winner_seat": view.and_then(|current| current.winner_seat),
        "is_game_over": view.map(|current| current.is_game_over),
        "your_seat": session.seat,
    })
}

// no test_usage necessary

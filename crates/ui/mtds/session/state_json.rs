use crate::Session;
use serde_json::{Value, json};

use crate::online;

pub fn state_json(session: &Session) -> Option<Value> {
    let view = session.view.as_ref()?;
    let seat = session.seat.unwrap_or(0);
    let opponent_seat = u32::from(seat == 0);
    let life_at = |seat: u32| {
        view.players.iter().find(|player| player.seat == seat).map_or(0, |player| player.life)
    };
    let screen_name = match session.screen {
        online::Screen::Start => "start",
        online::Screen::Waiting => "waiting",
        online::Screen::Board => "board",
        online::Screen::Closed => "closed",
    };
    Some(json!({
        "screen": screen_name,
        "revision": view.revision,
        "turn": view.turn_number,
        "step": format!("{:?}", view.step),
        "life": [life_at(0), life_at(1)],
        "life_you": life_at(seat),
        "life_opponent": life_at(opponent_seat),
        "active_seat": view.active_seat,
        "priority_seat": view.priority_seat,
        "winner_seat": view.winner_seat,
        "is_game_over": view.is_game_over,
        "your_seat": session.seat,
    }))
}

// no test_usage necessary

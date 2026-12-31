use serde_json::{Value, json};

use crate::Session;

pub fn zones_json(session: &Session) -> Vec<Value> {
    let Some(view) = session.board_view() else {
        return Vec::new();
    };
    let mut zones = Vec::new();
    for (index, player) in view.players.iter().enumerate() {
        let owner = if index == 0 { "you" } else { "opponent" };
        for (place, cards) in [
            ("battlefield", &player.battlefield),
            ("graveyard", &player.graveyard),
            ("exile", &player.exile),
        ] {
            for card in cards {
                zones.push(json!({
                    "name": card.name.clone().unwrap_or_default(),
                    "place": place,
                    "card": card.id,
                    "owner": owner,
                    "tapped": card.is_tapped(),
                    "attacking": card.attacking_seat.is_some(),
                }));
            }
        }
    }
    zones
}

// no test_usage necessary

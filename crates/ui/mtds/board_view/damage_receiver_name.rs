use verdigris_server::NumberedMove;

use crate::View;

pub fn damage_receiver_name(board: &View, candidate: &NumberedMove) -> String {
    if let Some(seat) = candidate.damage_receiver_player {
        return if seat == 1 {
            "Opponent".to_owned()
        } else {
            "You".to_owned()
        };
    }
    if let Some(card) = candidate.damage_receiver_card {
        for player in &board.players {
            for zone_card in
                player.battlefield.iter().chain(player.hand.iter()).chain(player.graveyard.iter())
            {
                if zone_card.id == card {
                    return zone_card.name().to_owned();
                }
            }
        }
    }
    "that creature".to_owned()
}

// no test_usage necessary

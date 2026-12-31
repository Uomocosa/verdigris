use crate::views::{ClickPlace, Clickable};
use crate::{BoardLayout, View};

pub fn portrait_items(board: &View, layout: &BoardLayout) -> Vec<Clickable> {
    board
        .players
        .iter()
        .map(|player| {
            let is_opponent = player.seat == 1;
            Clickable {
                name: if is_opponent {
                    "Opponent".to_owned()
                } else {
                    "You".to_owned()
                },
                place: ClickPlace::Portrait,
                card: None,
                rect: layout.avatar_rect(is_opponent),
                move_number: board
                    .moves
                    .iter()
                    .find(|candidate| candidate.target_player == Some(player.seat))
                    .map(|candidate| candidate.number),
            }
        })
        .collect()
}

// no test_usage necessary

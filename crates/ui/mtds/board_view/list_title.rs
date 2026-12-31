use verdigris_server::MoveKind;

use crate::View;
use crate::views;

pub fn list_title(board: &View, first: &views::Clickable) -> Option<String> {
    let number = first.move_number?;
    let candidate = board.moves.iter().find(|candidate| candidate.number == number)?;
    if !matches!(
        candidate.kind,
        MoveKind::Play | MoveKind::Cast | MoveKind::Ability | MoveKind::Mana | MoveKind::Attacker
    ) {
        return None;
    }
    let card_id = first.card.or(candidate.card)?;
    for player in &board.players {
        let cards = player
            .hand
            .iter()
            .chain(player.battlefield.iter())
            .chain(player.graveyard.iter())
            .chain(player.exile.iter())
            .chain(player.command_zone.iter())
            .chain(player.library.iter());
        for card in cards {
            if card.id == card_id && !card.name().is_empty() {
                return Some(card.name().to_owned());
            }
        }
    }
    board.stack.iter().find(|item| item.card == Some(card_id)).and_then(|item| item.name.clone())
}

// no test_usage necessary

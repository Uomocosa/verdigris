use verdigris_server::MoveKind;

use crate::{BoardView, View};

pub fn annotated_view(view: &BoardView) -> View {
    let mut annotated = view.view.clone();
    let question_open = annotated.question.is_some();
    let mut playable: Vec<u64> = Vec::new();
    let mut candidates: Vec<u64> = Vec::new();
    let mut selected_cards: Vec<u64> = Vec::new();
    for candidate in &annotated.moves {
        match candidate.kind {
            MoveKind::Play
            | MoveKind::Cast
            | MoveKind::Ability
            | MoveKind::Mana
            | MoveKind::Attacker
            | MoveKind::Blocker { .. } => {
                if let Some(card) = candidate.card {
                    playable.push(card);
                }
            }
            MoveKind::Target | MoveKind::Damage => {
                if candidate.kind == MoveKind::Target
                    && let Some(card) = candidate.card
                {
                    candidates.push(card);
                }
                if let Some(card) = candidate.damage_receiver_card {
                    candidates.push(card);
                }
            }
            _ => {}
        }
        if view.selected_moves.contains(&candidate.number) {
            if let Some(card) = candidate.card {
                selected_cards.push(card);
            }
            if let Some(card) = candidate.damage_receiver_card {
                selected_cards.push(card);
            }
        }
    }
    let lifted: Vec<u64> = BoardView::lifted_cards(&annotated, &view.selected_moves);
    for player in &mut annotated.players {
        let cards = player
            .hand
            .iter_mut()
            .chain(player.battlefield.iter_mut())
            .chain(player.graveyard.iter_mut())
            .chain(player.exile.iter_mut())
            .chain(player.command_zone.iter_mut())
            .chain(player.library.iter_mut());
        for card in cards {
            BoardView::annotate_card(
                card,
                card.id,
                question_open,
                &playable,
                &candidates,
                &selected_cards,
                &lifted,
            );
        }
    }
    annotated
}

#[cfg(test)]
mod tests {
    use super::annotated_view;
    use crate::{BoardView, EngineHost};

    #[test]
    fn test_usage() {
        let view = BoardView::from(verdigris_server::MagicMatch::from_engine_host(
            EngineHost::new_two_player(),
            0,
        ));
        let annotated = annotated_view(&view);
        assert_eq!(annotated.players.len(), 2);
        let playable_in_hand =
            annotated.players[0].hand.iter().filter(|card| card.is_playable()).count();
        assert!(
            playable_in_hand > 0,
            "a land or spell in the opening hand glows blue"
        );
    }
}

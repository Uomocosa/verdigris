use crate::{MagicMatch, View};

pub fn view(game: &mut MagicMatch, seat: u32) -> View {
    let seat = seat.min(1);
    game.settle(Some(seat));
    let board = game.host.snapshot(usize::try_from(seat).unwrap_or(0));
    let (numbered, offered) = game.offered_moves(seat, &board);
    if let Some(slot) = game.offered.get_mut(usize::try_from(seat).unwrap_or(0)) {
        *slot = offered;
    }
    let mut view = View::from_snapshot(&board, seat, game.revision, numbered);
    if let (Some(question), Some(choice)) = (&mut view.question, &board.pending_choice) {
        let source = match choice {
            verdigris_rule_engine::actions::Choice::Pick(pick) => pick.source,
            verdigris_rule_engine::actions::Choice::Modes(modes) => Some(modes.source),
            verdigris_rule_engine::actions::Choice::Number(number) => Some(number.source),
            verdigris_rule_engine::actions::Choice::CombatDamage(_)
            | verdigris_rule_engine::actions::Choice::Replacement(_) => None,
        };
        if let Some(source) = source {
            let name = game.thing_name(&board, source);
            if name != "card"
                && (question.text == "Choose a target"
                    || question.text == "Choose a number"
                    || question.text.ends_with("mode")
                    || question.text.ends_with("modes"))
            {
                question.text = format!("{} for {name}", question.text);
            }
        }
    }
    for (index, player) in view.players.iter_mut().enumerate() {
        if u32::try_from(index).unwrap_or(u32::MAX) == seat {
            continue;
        }
        for card in player.hand.iter_mut().chain(player.library.iter_mut()) {
            card.id = game.pseudonym_for(card.id);
            card.origin_id = game.pseudonym_for(card.origin_id);
        }
    }
    view
}

#[cfg(test)]
mod tests {
    use crate::{GameFormat, MagicMatch};

    use super::view;

    #[test]
    fn test_usage() {
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let mut game = MagicMatch::new(GameFormat::OneVsOne, &decks, 7).expect("a ready game");
        let mine = view(&mut game, 0);
        let theirs = view(&mut game, 1);
        assert_eq!(mine.revision, theirs.revision);
        assert!(mine.players[1].hand.iter().all(|card| card.name.is_none()));
        assert!(theirs.players[0].hand.iter().all(|card| card.name.is_none()));
        let hand_ids: Vec<u64> = theirs.players[0].hand.iter().map(|card| card.id).collect();
        let again = view(&mut game, 1);
        assert_eq!(
            again.players[0].hand.iter().map(|card| card.id).collect::<Vec<u64>>(),
            hand_ids,
            "a hidden card keeps its per-match name"
        );
        let own_ids: std::collections::BTreeSet<u64> =
            mine.players[0].hand.iter().map(|card| card.id).collect();
        assert!(
            hand_ids.iter().all(|id| !own_ids.contains(id)),
            "the other seat's names are not the real ids"
        );
    }
}

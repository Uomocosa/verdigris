use verdigris_rule_engine::actions;

use crate::magic_match;
use crate::{BoardSnapshot, MagicMatch, MoveKind, NumberedMove};

pub fn choice_moves(
    game: &mut MagicMatch,
    seat: u32,
    board: &BoardSnapshot,
) -> (Vec<NumberedMove>, Vec<magic_match::OfferedMove>) {
    let mut numbered: Vec<NumberedMove> = Vec::new();
    let mut offered: Vec<magic_match::OfferedMove> = Vec::new();
    let push_offer = |offer: magic_match::ChoiceOffer,
                      numbered: &mut Vec<NumberedMove>,
                      offered: &mut Vec<magic_match::OfferedMove>| {
        let number = u32::try_from(offered.len()).unwrap_or(u32::MAX);
        offered.push(magic_match::OfferedMove {
            number,
            seat,
            prepared: offer.prepared,
            kind: offer.kind,
        });
        numbered.push(NumberedMove {
            number,
            text: offer.text,
            card: offer.card,
            kind: offer.kind,
            target_player: offer.target_player,
            target_stack: offer.target_stack,
            damage_source: offer.damage_source,
            damage_receiver_card: offer.damage_receiver_card,
            damage_receiver_player: offer.damage_receiver_player,
            damage_total: offer.damage_total,
        });
    };
    let concede = |numbered: &mut Vec<NumberedMove>,
                   offered: &mut Vec<magic_match::OfferedMove>| {
        push_offer(
            magic_match::ChoiceOffer {
                prepared: magic_match::PreparedMove::Action(actions::Action::Concede),
                text: "Concede".to_owned(),
                card: None,
                kind: MoveKind::Concede,
                target_player: None,
                target_stack: None,
                damage_source: None,
                damage_receiver_card: None,
                damage_receiver_player: None,
                damage_total: None,
            },
            numbered,
            offered,
        );
    };
    let Some(choice) = board.pending_choice.clone() else {
        concede(&mut numbered, &mut offered);
        return (numbered, offered);
    };
    let legal = game.host.game.read_rules(|_answers, legal| legal.clone()).unwrap_or_default();
    let offers: Vec<magic_match::ChoiceOffer> = match &choice {
        actions::Choice::Pick(pick) if *pick.id == *verdigris_rule_engine::ORDER_TRIGGERS => {
            Vec::new()
        }
        actions::Choice::Pick(pick) => game.pick_offers(board, pick, &legal),
        actions::Choice::CombatDamage(damage) => game.damage_offers(board, damage),
        actions::Choice::Modes(modes) => game.mode_offers(board, modes, &legal),
        actions::Choice::Number(number) => game.number_offers(board, number, &legal),
        actions::Choice::Replacement(_) => Vec::new(),
    };
    for offer in offers {
        push_offer(offer, &mut numbered, &mut offered);
    }
    concede(&mut numbered, &mut offered);
    (numbered, offered)
}

#[cfg(test)]
mod tests {
    use crate::{GameFormat, MagicMatch};

    use super::choice_moves;

    #[test]
    fn test_usage() {
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let mut game = MagicMatch::new(GameFormat::OneVsOne, &decks, 7).expect("a ready game");
        let board = game.host.snapshot(0);
        let (numbered, offered) = choice_moves(&mut game, 0, &board);
        assert_eq!(numbered.len(), 1, "no question is open at the start");
        assert_eq!(offered.len(), 1);
    }
}

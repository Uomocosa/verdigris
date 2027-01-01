use verdigris_rule_engine::actions;
use verdigris_rule_engine::rules;
use verdigris_rule_engine::turns;

use crate::magic_match::{ChoiceOffer, PreparedMove};
use crate::{BoardSnapshot, MagicMatch, MoveKind};

pub fn combat_offers(
    game: &MagicMatch,
    board: &BoardSnapshot,
    legal: &actions::LegalActions,
) -> Vec<ChoiceOffer> {
    let mut offers: Vec<ChoiceOffer> = Vec::new();
    if game.declared_step == Some(board.step) {
        return offers;
    }
    if board.step == turns::Step::DeclareAttackers {
        for (attacker, legality) in &legal.attackers {
            if *legality == rules::Legality::Legal {
                offers.push(ChoiceOffer {
                    prepared: PreparedMove::Attacker(*attacker),
                    text: "Attack".to_owned(),
                    card: Some(attacker.to_bits()),
                    kind: MoveKind::Attacker,
                    target_player: None,
                    target_stack: None,
                    damage_source: None,
                    damage_receiver_card: None,
                    damage_receiver_player: None,
                    damage_total: None,
                });
            }
        }
    }
    if board.step == turns::Step::DeclareBlockers {
        for (assignment, legality) in &legal.blocks {
            if *legality == rules::Legality::Legal {
                offers.push(ChoiceOffer {
                    prepared: PreparedMove::Blocker(*assignment),
                    text: format!(
                        "Block {} with {}",
                        game.display_name(board, assignment.attacker),
                        game.display_name(board, assignment.blocker)
                    ),
                    card: Some(assignment.blocker.to_bits()),
                    kind: MoveKind::Blocker {
                        blocks: Some(assignment.attacker.to_bits()),
                    },
                    target_player: None,
                    target_stack: None,
                    damage_source: None,
                    damage_receiver_card: None,
                    damage_receiver_player: None,
                    damage_total: None,
                });
            }
        }
    }
    offers
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::actions;

    use crate::{GameFormat, MagicMatch};

    use super::combat_offers;

    #[test]
    fn test_usage() {
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let mut game = MagicMatch::new(GameFormat::OneVsOne, &decks, 7).expect("a ready game");
        let board = game.host.snapshot(0);
        assert_eq!(
            combat_offers(&game, &board, &actions::LegalActions::default()),
            Vec::new()
        );
    }
}

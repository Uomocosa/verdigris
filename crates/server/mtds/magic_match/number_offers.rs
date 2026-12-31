use verdigris_rule_engine::actions;
use verdigris_rule_engine::rules;

use crate::magic_match::{ChoiceOffer, PreparedMove};
use crate::{BoardSnapshot, MagicMatch, MoveKind};

pub fn number_offers(
    game: &MagicMatch,
    board: &BoardSnapshot,
    number: &actions::NumberChoice,
    legal: &actions::LegalActions,
) -> Vec<ChoiceOffer> {
    let mut offers: Vec<ChoiceOffer> = Vec::new();
    let source_name = game.thing_name(board, number.source);
    for (action, legality) in &legal.actions {
        if *legality != rules::Legality::Legal {
            continue;
        }
        let actions::Action::ChooseNumber(value) = action else {
            continue;
        };
        offers.push(ChoiceOffer {
            prepared: PreparedMove::Number(*value),
            text: format!("Choose {value} for {source_name}"),
            card: Some(number.source.to_bits()),
            kind: MoveKind::Number,
            target_player: None,
            target_stack: None,
            damage_source: None,
            damage_receiver_card: None,
            damage_receiver_player: None,
            damage_total: None,
        });
    }
    if offers.is_empty() {
        for value in 0..=number.maximum {
            offers.push(ChoiceOffer {
                prepared: PreparedMove::Number(value),
                text: format!("Choose {value} for {source_name}"),
                card: Some(number.source.to_bits()),
                kind: MoveKind::Number,
                target_player: None,
                target_stack: None,
                damage_source: None,
                damage_receiver_card: None,
                damage_receiver_player: None,
                damage_total: None,
            });
        }
    }
    offers
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use verdigris_rule_engine::actions;

    use crate::{GameFormat, MagicMatch};

    use super::number_offers;

    #[test]
    fn test_usage() {
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let mut game = MagicMatch::new(GameFormat::OneVsOne, &decks, 7).expect("a ready game");
        let board = game.host.snapshot(0);
        let number = verdigris_rule_engine::actions::NumberChoice {
            player: verdigris_rule_engine::players::PlayerId(Entity::PLACEHOLDER),
            source: Entity::PLACEHOLDER,
            maximum: 2,
        };
        assert_eq!(
            number_offers(&game, &board, &number, &actions::LegalActions::default()).len(),
            3
        );
    }
}

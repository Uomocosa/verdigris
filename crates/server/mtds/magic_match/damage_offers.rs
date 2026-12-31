use verdigris_rule_engine::actions;

use crate::magic_match::{ChoiceOffer, PreparedMove};
use crate::{BoardSnapshot, MagicMatch, MoveKind};

pub fn damage_offers(
    game: &MagicMatch,
    board: &BoardSnapshot,
    damage: &actions::CombatDamageChoice,
) -> Vec<ChoiceOffer> {
    let mut offers: Vec<ChoiceOffer> = Vec::new();
    for required in &damage.needed {
        let source_name = game.thing_name(board, required.source);
        for target in &required.legal {
            let receiver_player = board
                .players
                .iter()
                .position(|player| player.id == *target)
                .map(|seat| u32::try_from(seat).unwrap_or(u32::MAX));
            offers.push(ChoiceOffer {
                prepared: PreparedMove::Damage {
                    source: required.source,
                    target: *target,
                },
                text: format!(
                    "Assign {source_name} damage to {}",
                    game.thing_name(board, *target)
                ),
                card: Some(required.source.to_bits()),
                kind: MoveKind::Damage,
                target_player: None,
                target_stack: None,
                damage_source: Some(required.source.to_bits()),
                damage_receiver_card: receiver_player.is_none().then_some(target.to_bits()),
                damage_receiver_player: receiver_player,
                damage_total: Some(required.amount),
            });
        }
    }
    offers
}

#[cfg(test)]
mod tests {
    use crate::{GameFormat, MagicMatch};

    use super::damage_offers;

    #[test]
    fn test_usage() {
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let mut game = MagicMatch::new(GameFormat::OneVsOne, &decks, 7).expect("a ready game");
        let board = game.host.snapshot(0);
        let damage = verdigris_rule_engine::actions::CombatDamageChoice {
            player: verdigris_rule_engine::players::PlayerId(bevy::prelude::Entity::PLACEHOLDER),
            needed: Vec::new(),
        };
        assert_eq!(damage_offers(&game, &board, &damage), Vec::new());
    }
}

use verdigris_rule_engine::actions;
use verdigris_rule_engine::cards::{Color, LandType, ManaType};

use crate::magic_match;
use crate::{BoardSnapshot, MagicMatch};

pub fn mana_moves(
    game: &MagicMatch,
    board: &BoardSnapshot,
    seat: u32,
) -> Vec<magic_match::ManaOffer> {
    let _ = game;
    let mut offers: Vec<magic_match::ManaOffer> = Vec::new();
    let Some(own_player) = board.players.get(usize::try_from(seat).unwrap_or(0)) else {
        return offers;
    };
    for card in &own_player.battlefield {
        if card.is_tapped() || !card.has_mana_ability() || card.definition.is_none() {
            continue;
        }
        let land_colors: Vec<Color> =
            card.current_characteristics.as_ref().map_or_else(Vec::new, |current| {
                current
                    .subtypes
                    .iter_known()
                    .filter_map(LandType::from_subtype)
                    .map(LandType::color)
                    .collect()
            });
        let mut produces: Vec<ManaType> = Vec::new();
        for color in land_colors.into_iter().chain(card.colors()) {
            let mana = ManaType::from(color);
            if !produces.contains(&mana) {
                produces.push(mana);
            }
        }
        if produces.is_empty() {
            produces.push(ManaType::Colorless);
        }
        for mana in produces {
            let color_name = match mana {
                ManaType::Color(Color::White) => "white",
                ManaType::Color(Color::Blue) => "blue",
                ManaType::Color(Color::Black) => "black",
                ManaType::Color(Color::Red) => "red",
                ManaType::Color(Color::Green) => "green",
                ManaType::Colorless => "colorless",
            };
            offers.push(magic_match::ManaOffer {
                action: actions::Action::ActivateManaAbility {
                    source: card.entity,
                    produces: mana,
                },
                text: format!("Tap {} for {color_name}", card.name()),
                card: card.entity.to_bits(),
            });
        }
    }
    offers
}

#[cfg(test)]
mod tests {
    use crate::{GameFormat, MagicMatch};

    use super::mana_moves;

    #[test]
    fn test_usage() {
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let mut game = MagicMatch::new(GameFormat::OneVsOne, &decks, 7).expect("a ready game");
        let board = game.host.snapshot(0);
        assert!(
            mana_moves(&game, &board, 0).is_empty(),
            "no lands are on the battlefield yet"
        );
    }
}

use verdigris_rule_engine::cards;
use verdigris_rule_engine::testing::{MockGame, P1, P2};

use crate::magic_match;
use crate::{EngineHost, GameFormat, MagicMatch, MatchError};

pub fn build_host(
    format: GameFormat,
    deck_names: &[String],
    seed: u64,
) -> Result<(EngineHost, u32), MatchError> {
    let mut per_seat: Vec<Vec<cards::CardDefinition>> = Vec::new();
    for deck_name in deck_names {
        let names: &[&str] = match (format, deck_name.as_str()) {
            (GameFormat::OneVsOne, "Green-Red") => magic_match::constants::GREEN_RED_DECK,
            (GameFormat::OneVsOne, "Blue-Black") => magic_match::constants::BLUE_BLACK_DECK,
            _ => return Err(MatchError::UnknownDeck),
        };
        let mut deck: Vec<cards::CardDefinition> = Vec::new();
        for card_name in names {
            let card = verdigris_rule_engine::testing::ALL_CARDS
                .iter()
                .find(|candidate| *candidate.name == *card_name)
                .ok_or(MatchError::UnknownCard)?;
            deck.push(cards::CardDefinition::from(*card));
        }
        let mut state = seed.wrapping_add(0x2545_F491_4F6C_DD1D).wrapping_add(
            u64::try_from(per_seat.len()).unwrap_or(0).wrapping_mul(0x9E37_79B9_7F4A_7C15),
        );
        for index in (1..deck.len()).rev() {
            let bound = u64::try_from(index.saturating_add(1)).unwrap_or(1);
            let other =
                usize::try_from(MagicMatch::next_random(&mut state).rem_euclid(bound)).unwrap_or(0);
            deck.swap(index, other);
        }
        per_seat.push(deck);
    }
    let mut decks = per_seat.into_iter();
    let first_deck = decks.next().ok_or(MatchError::WrongNumberOfDecks)?;
    let second_deck = decks.next().ok_or(MatchError::WrongNumberOfDecks)?;
    if decks.next().is_some() {
        return Err(MatchError::WrongNumberOfDecks);
    }
    let deal = |deck: Vec<cards::CardDefinition>| {
        let mut cards = deck.into_iter();
        let hand: Vec<cards::CardDefinition> = cards.by_ref().take(7).collect();
        let library: Vec<cards::CardDefinition> = cards.collect();
        (hand, library)
    };
    let (first_hand, first_library) = deal(first_deck);
    let (second_hand, second_library) = deal(second_deck);
    let mut starter_state = seed ^ 0xA076_1D64_78BD_642F;
    let starting_seat = u32::try_from(MagicMatch::next_random(&mut starter_state) % 2).unwrap_or(0);
    let first = P1.hand(first_hand).library(first_library).life(format.starting_life());
    let second = P2.hand(second_hand).library(second_library).life(format.starting_life());
    let (mut game, players): (MockGame, [_; 2]) = if starting_seat == 0 {
        MockGame::new([first, second])
    } else {
        MockGame::new([first, second.active()])
    };
    game.tick();
    Ok((EngineHost { game, players }, starting_seat))
}

#[cfg(test)]
mod tests {
    use crate::GameFormat;

    use super::build_host;

    #[test]
    fn test_usage() {
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let (host, starting_seat) =
            build_host(GameFormat::OneVsOne, &decks, 7).expect("ready decks");
        assert!(starting_seat < 2);
        assert_eq!(host.players.len(), 2);
        assert!(matches!(
            build_host(
                GameFormat::OneVsOne,
                &["Missing".to_owned(), "Blue-Black".to_owned()],
                7
            ),
            Err(crate::MatchError::UnknownDeck)
        ));
    }
}

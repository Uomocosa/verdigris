use std::collections::BTreeMap;

use atomic_delegate_macros::atomic_delegates;

use crate::magic_match::{ManaOffer, OfferedMove};
use crate::{BoardSnapshot, EngineHost, GameFormat, MatchError, NumberedMove, View};

pub struct MagicMatch {
    pub(crate) format: GameFormat,
    pub(crate) deck_names: Vec<String>,
    pub(crate) host: EngineHost,
    pub(crate) revision: u64,
    pub(crate) auto_pass: [bool; 2],
    pub(crate) starting_seat: u32,
    pub(crate) offered: [Vec<OfferedMove>; 2],
    pub(crate) hidden_ids: BTreeMap<u64, u64>,
    pub(crate) hidden_rng: u64,
}

impl MagicMatch {
    pub fn new(format: GameFormat, deck_names: &[String], seed: u64) -> Result<Self, MatchError> {
        if deck_names.len() != 2 {
            return Err(MatchError::WrongNumberOfDecks);
        }
        let (host, starting_seat) = Self::build_host(format, deck_names, seed)?;
        let mut game = Self {
            format,
            deck_names: deck_names.to_vec(),
            host,
            revision: 0,
            auto_pass: [true, true],
            starting_seat,
            offered: [Vec::new(), Vec::new()],
            hidden_ids: std::collections::BTreeMap::new(),
            hidden_rng: seed ^ 0xE703_7ED1_A0B4_28DB,
        };
        game.settle();
        Ok(game)
    }

    #[must_use]
    pub fn ready_deck_names(format: GameFormat) -> Vec<String> {
        match format {
            GameFormat::OneVsOne => vec!["Green-Red".to_owned(), "Blue-Black".to_owned()],
            GameFormat::CommanderOneVsOne => Vec::new(),
        }
    }
}

#[atomic_delegates]
impl MagicMatch {
    #[must_use]
    pub fn view(&mut self, seat: u32) -> View {}

    pub fn take(
        &mut self,
        seat: u32,
        revision: u64,
        moves: &[u32],
        amounts: &[u32],
    ) -> Result<(), MatchError> {
    }

    pub fn set_auto_pass(&mut self, seat: u32, enabled: bool) {}

    pub fn restart(&mut self, seed: u64) {}
}

#[atomic_delegates]
impl MagicMatch {
    pub(crate) fn build_host(
        format: GameFormat,
        deck_names: &[String],
        seed: u64,
    ) -> Result<(EngineHost, u32), MatchError> {
    }

    pub(crate) fn settle(&mut self) {}

    pub(crate) fn offered_moves(
        &mut self,
        seat: u32,
        board: &BoardSnapshot,
    ) -> (Vec<NumberedMove>, Vec<OfferedMove>) {
    }

    pub(crate) fn pseudonym_for(&mut self, real_id: u64) -> u64 {}

    #[must_use]
    pub(crate) fn mana_moves(&self, board: &BoardSnapshot, seat: u32) -> Vec<ManaOffer> {}

    pub(crate) fn display_name(
        &self,
        board: &BoardSnapshot,
        entity: bevy::prelude::Entity,
    ) -> String {
    }

    pub(crate) const fn next_random(state: &mut u64) -> u64 {}
}

#[cfg(test)]
mod tests {
    use crate::{GameFormat, MagicMatch, MoveKind};

    #[test]
    fn test_usage() {
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let mut game = MagicMatch::new(GameFormat::OneVsOne, &decks, 7).expect("a ready game");
        let starting = game.host.snapshot(0).players.iter().position(|_| true).expect("a seat");
        let _ = starting;
        let seat = game.starting_seat;
        let view = game.view(seat);
        assert_eq!(view.players.len(), 2);
        assert_eq!(
            view.players[usize::try_from(seat).expect("a seat")].life,
            20
        );
        assert_eq!(
            view.players[usize::try_from(seat).expect("a seat")].hand.len(),
            7,
            "seven cards are dealt"
        );
        assert!(
            view.moves.iter().any(|candidate| candidate.kind == MoveKind::Pass),
            "the starting seat can pass: {:?}",
            view.moves
        );
        assert!(
            view.moves.iter().any(|candidate| candidate.kind == MoveKind::Concede),
            "the starting seat can concede: {:?}",
            view.moves
        );
        let revision = view.revision;
        let land_move = view
            .moves
            .iter()
            .find(|candidate| candidate.kind == MoveKind::Play)
            .map(|candidate| candidate.number);
        assert_eq!(
            MagicMatch::ready_deck_names(GameFormat::OneVsOne),
            vec!["Green-Red".to_owned(), "Blue-Black".to_owned()]
        );
        assert!(matches!(
            MagicMatch::new(GameFormat::OneVsOne, &["Green-Red".to_owned()], 7),
            Err(crate::MatchError::WrongNumberOfDecks)
        ));
        assert!(matches!(
            MagicMatch::new(GameFormat::CommanderOneVsOne, &decks, 7),
            Err(crate::MatchError::UnknownDeck)
        ));
        if let Some(number) = land_move {
            game.take(seat, revision, &[number], &[]).expect("playing the land is accepted");
            let after = game.view(seat);
            assert!(
                after.revision > revision,
                "a taken move raises the revision"
            );
        }
    }
}

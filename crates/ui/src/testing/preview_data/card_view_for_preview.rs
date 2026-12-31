use verdigris_rule_engine::testing::{GRIZZLY_BEARS, MockGame, P1, P2};

use crate::EngineHost;
use crate::testing;
use crate::{CardView, View};

#[must_use]
pub fn card_view_for_preview(state: testing::CardPreviewState) -> CardView {
    match state {
        testing::CardPreviewState::UntappedForest => {
            let mut host = EngineHost::new_two_player();
            View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new())
                .players
                .first()
                .expect("two players")
                .hand
                .iter()
                .find(|card| card.name() == "Forest")
                .expect("a Forest in the opening hand")
                .clone()
        }
        testing::CardPreviewState::UntappedGrizzlyBears => {
            let (game, players) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
            let mut host = EngineHost { game, players };
            View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new())
                .players
                .first()
                .expect("two players")
                .battlefield
                .first()
                .expect("an untapped Grizzly Bears")
                .clone()
        }
        testing::CardPreviewState::TappedGrizzlyBears => {
            let (game, players) = MockGame::new([P1.battlefield_tapped([GRIZZLY_BEARS]), P2]);
            let mut host = EngineHost { game, players };
            View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new())
                .players
                .first()
                .expect("two players")
                .battlefield
                .first()
                .expect("a tapped Grizzly Bears")
                .clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::CardPreviewState;
    use crate::testing::card_view_for_preview;

    #[test]
    fn test_usage() {
        let forest = card_view_for_preview(CardPreviewState::UntappedForest);
        assert_eq!(forest.name(), "Forest");
        assert!(!forest.is_tapped());
        let untapped_bears = card_view_for_preview(CardPreviewState::UntappedGrizzlyBears);
        assert_eq!(untapped_bears.name(), "Grizzly Bears");
        assert!(!untapped_bears.is_tapped());
        let bears = card_view_for_preview(CardPreviewState::TappedGrizzlyBears);
        assert_eq!(bears.name(), "Grizzly Bears");
        assert!(bears.is_tapped());
    }
}

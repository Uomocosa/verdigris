use crate::View;

pub fn target_names(board: &View, item: &verdigris_server::StackItemView) -> Vec<String> {
    let targets: Vec<String> = item
        .targets
        .iter()
        .map(|target| match target {
            verdigris_server::StackTargetView::Player(seat) => {
                if *seat == 0 {
                    "You".to_owned()
                } else {
                    "Opponent".to_owned()
                }
            }
            verdigris_server::StackTargetView::Card(card_id) => board
                .players
                .iter()
                .flat_map(|player| {
                    player
                        .battlefield
                        .iter()
                        .chain(player.hand.iter())
                        .chain(player.graveyard.iter())
                })
                .find(|card| card.id == *card_id)
                .map_or_else(|| "a card".to_owned(), |card| card.name().to_owned()),
        })
        .collect();
    targets
}

// no test_usage necessary

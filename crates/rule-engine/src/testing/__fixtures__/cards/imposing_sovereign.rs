use crate::testing::prelude::*;

pub const IMPOSING_SOVEREIGN: Card = Card {
    name: TestCardName("Imposing Sovereign"),
    definition: || {
        card! {
            cards::creature("Imposing Sovereign", cost![1, W], pt!(2, 1)).subtype(cards::HUMAN);
            all(card_type(CREATURE) & controlled_by(OPPONENT)).enter_tapped(),
        }
    },
};

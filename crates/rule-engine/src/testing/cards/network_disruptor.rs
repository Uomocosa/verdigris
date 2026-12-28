use crate::testing::prelude::*;

pub const NETWORK_DISRUPTOR: Card = Card {
    name: TestCardName("Network Disruptor"),
    definition: || {
        card! {
            cards::creature("Network Disruptor", cost![U], pt!(1, 1))
                .subtype(vocabulary::MOONFOLK)
                .subtype(vocabulary::WIZARD);
            flying(),
        }
    },
};

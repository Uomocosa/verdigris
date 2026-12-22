use crate::testing::prelude::*;

pub const CHARGING_BINOX: Card = Card {
    name: TestCardName("Charging Binox"),
    definition: || {
        card! {
            cards::creature("Charging Binox", cost![7, G], pt!(7, 5)).subtype(cards::SubtypeId("205.3m/beast"));
            assist(),
            trample(),
        }
    },
};

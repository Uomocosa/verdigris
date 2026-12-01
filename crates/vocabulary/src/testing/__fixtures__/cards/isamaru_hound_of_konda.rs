use crate::card_text::cards;
use crate::cost;
use crate::pt;
use crate::terms;
use crate::testing;

pub const ISAMARU_HOUND_OF_KONDA: testing::ReferenceCard = testing::ReferenceCard {
    name: "Isamaru, Hound of Konda",
    definition: || {
        cards::creature("Isamaru, Hound of Konda", cost![W], pt!(2, 2))
            .supertype(terms::Supertype::Legendary)
    },
};

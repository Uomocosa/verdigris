use crate::THIS;
use crate::abilities;
use crate::card;
use crate::cards;
use crate::cost;
use crate::pt;
use crate::testing;

pub const BORDERLAND_MARAUDER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Borderland Marauder",
    definition: || {
        card! {
            cards::creature("Borderland Marauder", cost![1, R], pt!(1, 2))
                .subtype(cards::HUMAN);
            abilities::whenever(THIS.attacks(), THIS.get(pt!(+2, +0))),
        }
    },
};

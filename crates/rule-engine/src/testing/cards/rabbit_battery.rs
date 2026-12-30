use crate::EQUIPMENT;
use crate::testing::prelude::*;
use magic_vocabulary::RABBIT;

pub const RABBIT_BATTERY: Card = Card {
    name: TestCardName("Rabbit Battery"),
    definition: || {
        card! {
            cards::artifact_creature("Rabbit Battery", cost![R], pt!(1, 1))
                .subtype(EQUIPMENT)
                .subtype(RABBIT);
            haste(),
            equipped().get(pt!(1, 1)),
            equipped().gain(haste()),
            reconfigure(cost![R]),
        }
    },
};

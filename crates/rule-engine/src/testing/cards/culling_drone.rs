use crate::testing::prelude::*;

pub const CULLING_DRONE: Card = Card {
    name: TestCardName("Culling Drone"),
    definition: || {
        card! {
            cards::creature("Culling Drone", cost![1, B], pt!(2, 2))
                .subtype(magic_vocabulary::ELDRAZI)
                .subtype(magic_vocabulary::DRONE);
            devoid(),
            ingest(),
        }
    },
};

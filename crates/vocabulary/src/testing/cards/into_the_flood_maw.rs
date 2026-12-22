use crate::prelude::*;

pub const INTO_THE_FLOOD_MAW: testing::ReferenceCard = testing::ReferenceCard {
    name: "Into the Flood Maw",
    definition: || {
        card! {
            cards::instant("Into the Flood Maw", cost![U]);
            gift(),
            gift_a_tapped_fish()
                .to(target(1, permanent() & !land() & controlled_by(OPPONENT)))
                .then(|_| {
                    put(target(1, permanent() & !land() & controlled_by(OPPONENT)))
                        .into(HAND.of(OWNER))
                }),
        }
    },
};
// no test_usage necessary

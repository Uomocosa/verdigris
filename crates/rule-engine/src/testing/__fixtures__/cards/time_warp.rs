use crate::testing::prelude::*;

pub const TIME_WARP: Card = Card {
    name: TestCardName("Time Warp"),
    definition: || {
        cards::sorcery("Time Warp", cost![3, U, U]).spell(target(1, PLAYER).takes_an_extra_turn())
    },
};

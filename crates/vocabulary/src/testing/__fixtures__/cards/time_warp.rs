use crate::PLAYER;
use crate::card_text;
use crate::card_text::cards;
use crate::cost;
use crate::testing;

pub const TIME_WARP: testing::ReferenceCard = testing::ReferenceCard {
    name: "Time Warp",
    definition: || {
        cards::sorcery("Time Warp", cost![3, U, U])
            .spell(card_text::target(1, PLAYER).takes_an_extra_turn())
    },
};

use crate::PLAYER;
use crate::SPIRIT;
use crate::card;
use crate::card_text;
use crate::card_text::cards;
use crate::cost;
use crate::pt;
use crate::testing;

pub const SPIRIT_OF_THE_LABYRINTH: testing::ReferenceCard = testing::ReferenceCard {
    name: "Spirit of the Labyrinth",
    definition: || {
        card! {
            cards::creature("Spirit of the Labyrinth", cost![1, W], pt!(3, 1))
                .subtype(SPIRIT);
            card_text::all(PLAYER).limit_draws_per_turn(1),
        }
    },
};

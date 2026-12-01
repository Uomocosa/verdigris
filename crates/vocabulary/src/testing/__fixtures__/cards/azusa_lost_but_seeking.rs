use crate::HUMAN;
use crate::MONK;
use crate::card;
use crate::card_text;
use crate::card_text::cards;
use crate::cost;
use crate::pt;
use crate::terms;
use crate::testing;

pub const AZUSA_LOST_BUT_SEEKING: testing::ReferenceCard = testing::ReferenceCard {
    name: "Azusa, Lost but Seeking",
    definition: || {
        card! {
            cards::creature("Azusa, Lost but Seeking", cost![2, G], pt!(1, 2))
                .supertype(terms::Supertype::Legendary)
                .subtype(HUMAN)
                .subtype(MONK);
            card_text::you().play_additional_lands(2),
        }
    },
};

use crate::card_text;
use crate::card_text::cards;
use crate::cost;
use crate::testing;

pub const UNLEASH_FURY: testing::ReferenceCard = testing::ReferenceCard {
    name: "Unleash Fury",
    definition: || {
        cards::instant("Unleash Fury", cost![1, R]).spell(card_text::double_power(
            card_text::target(1, card_text::creature()),
        ))
    },
};

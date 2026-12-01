use crate::card_text;
use crate::card_text::cards;
use crate::cost;
use crate::rules;
use crate::testing;

pub const BLESSED_WIND: testing::ReferenceCard = testing::ReferenceCard {
    name: "Blessed Wind",
    definition: || {
        cards::sorcery("Blessed Wind", cost![7, W, W])
            .spell(card_text::target(1, rules::PLAYER).do_(card_text::set_life_total(20)))
    },
};

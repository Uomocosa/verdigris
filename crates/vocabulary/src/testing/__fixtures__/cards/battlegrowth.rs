use crate::PLUS_ONE_PLUS_ONE;
use crate::card_text;
use crate::card_text::cards;
use crate::cost;
use crate::testing;

pub const BATTLEGROWTH: testing::ReferenceCard = testing::ReferenceCard {
    name: "Battlegrowth",
    definition: || {
        cards::instant("Battlegrowth", cost![G])
            .spell(card_text::target(1, card_text::creature()).get(1 * PLUS_ONE_PLUS_ONE))
    },
};

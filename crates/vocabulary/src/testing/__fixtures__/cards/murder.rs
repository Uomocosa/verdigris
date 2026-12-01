use crate::card_text;
use crate::card_text::cards;
use crate::cost;
use crate::creature;
use crate::testing;

pub const MURDER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Murder",
    definition: || {
        cards::instant("Murder", cost![1, B, B])
            .spell(card_text::destroy(card_text::target(1, creature())))
    },
};

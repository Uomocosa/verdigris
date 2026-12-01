use crate::prelude::*;
pub const MURDER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Murder",
    definition: || {
        cards::instant("Murder", cost![1, B, B])
            .spell(card_text::destroy(card_text::target(1, creature())))
    },
};

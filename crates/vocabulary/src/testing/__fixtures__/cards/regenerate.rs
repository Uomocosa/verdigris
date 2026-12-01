use crate::prelude::*;
pub const REGENERATE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Regenerate",
    definition: || {
        cards::instant("Regenerate", cost![1, G]).spell(card_text::regenerate(card_text::target(
            1,
            card_text::creature(),
        )))
    },
};

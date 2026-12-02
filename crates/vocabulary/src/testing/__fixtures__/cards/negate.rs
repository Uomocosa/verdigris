use crate::prelude::*;
pub const NEGATE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Negate",
    definition: || {
        cards::instant("Negate", cost![1, U]).spell(card_text::counter(card_text::target(
            1,
            noncreature_spell(),
        )))
    },
};

use crate::prelude::*;
pub const DEMYSTIFY: testing::ReferenceCard = testing::ReferenceCard {
    name: "Demystify",
    definition: || {
        cards::instant("Demystify", cost![W])
            .spell(card_text::destroy(card_text::target(1, enchantment())))
    },
};

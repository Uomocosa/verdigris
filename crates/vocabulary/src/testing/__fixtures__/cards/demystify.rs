use crate::card_text;
use crate::card_text::cards;
use crate::cost;
use crate::enchantment;
use crate::testing;

pub const DEMYSTIFY: testing::ReferenceCard = testing::ReferenceCard {
    name: "Demystify",
    definition: || {
        cards::instant("Demystify", cost![W])
            .spell(card_text::destroy(card_text::target(1, enchantment())))
    },
};

use crate::card_text;
use crate::card_text::cards;
use crate::cost;
use crate::noncreature_spell;
use crate::testing;

pub const NEGATE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Negate",
    definition: || {
        cards::instant("Negate", cost![1, U]).spell(card_text::counter(card_text::target(
            1,
            noncreature_spell(),
        )))
    },
};

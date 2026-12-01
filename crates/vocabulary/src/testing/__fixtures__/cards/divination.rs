use crate::prelude::*;
pub const DIVINATION: testing::ReferenceCard = testing::ReferenceCard {
    name: "Divination",
    definition: || cards::sorcery("Divination", cost![2, U]).spell(card_text::draw(2)),
};

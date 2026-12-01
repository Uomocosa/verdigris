use crate::card_text;
use crate::card_text::cards;
use crate::cost;
use crate::testing;

pub const DIVINATION: testing::ReferenceCard = testing::ReferenceCard {
    name: "Divination",
    definition: || cards::sorcery("Divination", cost![2, U]).spell(card_text::draw(2)),
};

use crate::PLAYER;
use crate::card_text;
use crate::card_text::cards;
use crate::cost;
use crate::testing;

pub const TOME_SCOUR: testing::ReferenceCard = testing::ReferenceCard {
    name: "Tome Scour",
    definition: || {
        cards::sorcery("Tome Scour", cost![U]).spell(card_text::target(1, PLAYER).mill(5))
    },
};

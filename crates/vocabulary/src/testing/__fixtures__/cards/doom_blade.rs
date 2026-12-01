use crate::card_text;
use crate::card_text::cards;
use crate::cost;
use crate::nonblack_creature;
use crate::testing;

pub const DOOM_BLADE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Doom Blade",
    definition: || {
        cards::instant("Doom Blade", cost![1, B]).spell(card_text::destroy(card_text::target(
            1,
            nonblack_creature(),
        )))
    },
};

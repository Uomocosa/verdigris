use crate::card_text;
use crate::card_text::cards;
use crate::cost;
use crate::spell;
use crate::testing;

pub const CANCEL: testing::ReferenceCard = testing::ReferenceCard {
    name: "Cancel",
    definition: || {
        cards::instant("Cancel", cost![1, U, U])
            .spell(card_text::counter(card_text::target(1, spell())))
    },
};

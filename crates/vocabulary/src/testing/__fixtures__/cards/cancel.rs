use crate::prelude::*;
pub const CANCEL: testing::ReferenceCard = testing::ReferenceCard {
    name: "Cancel",
    definition: || {
        cards::instant("Cancel", cost![1, U, U])
            .spell(card_text::counter(card_text::target(1, spell())))
    },
};

use crate::prelude::*;
pub const DISFIGURE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Disfigure",
    definition: || {
        cards::instant("Disfigure", cost![B])
            .spell(card_text::target(1, creature()).get(pt!(-2, -2)))
    },
};

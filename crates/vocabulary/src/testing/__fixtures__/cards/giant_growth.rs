use crate::prelude::*;
pub const GIANT_GROWTH: testing::ReferenceCard = testing::ReferenceCard {
    name: "Giant Growth",
    definition: || {
        cards::instant("Giant Growth", cost![G])
            .spell(card_text::target(1, creature()).get(pt!(3, 3)))
    },
};

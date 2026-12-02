use crate::prelude::*;
pub const LIGHTNING_BOLT: testing::ReferenceCard = testing::ReferenceCard {
    name: "Lightning Bolt",
    definition: || {
        cards::instant("Lightning Bolt", cost![R])
            .spell(THIS.deals(card_text::damage(3)).to(card_text::target(1, any_target())))
    },
};

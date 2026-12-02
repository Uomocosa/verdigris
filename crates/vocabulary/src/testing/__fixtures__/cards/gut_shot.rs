use crate::prelude::*;
pub const GUT_SHOT: testing::ReferenceCard = testing::ReferenceCard {
    name: "Gut Shot",
    definition: || {
        cards::instant(
            "Gut Shot",
            logic::Cost::default().with_phyrexian(terms::Color::Red),
        )
        .spell(THIS.deals(card_text::damage(1)).to(card_text::target(1, any_target())))
    },
};

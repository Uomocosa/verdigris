use crate::THIS;
use crate::any_target;
use crate::card_text;
use crate::cards;
use crate::rules;
use crate::testing;

pub const GUT_SHOT: testing::ReferenceCard = testing::ReferenceCard {
    name: "Gut Shot",
    definition: || {
        cards::instant(
            "Gut Shot",
            cards::Cost::default().with_phyrexian(cards::Color::Red),
        )
        .spell(THIS.deals(rules::damage(1)).to(card_text::target(1, any_target())))
    },
};

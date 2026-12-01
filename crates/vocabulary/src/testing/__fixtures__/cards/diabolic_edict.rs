use crate::card_text;
use crate::card_text::cards;
use crate::cost;
use crate::rules;
use crate::testing;

pub const DIABOLIC_EDICT: testing::ReferenceCard = testing::ReferenceCard {
    name: "Diabolic Edict",
    definition: || {
        cards::sorcery("Diabolic Edict", cost![1, B])
            .spell(card_text::target(1, rules::PLAYER).sacrifice(1))
    },
};

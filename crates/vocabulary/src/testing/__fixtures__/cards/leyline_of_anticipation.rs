use crate::card;
use crate::card_text;
use crate::cost;
use crate::terms;
use crate::testing;

pub const LEYLINE_OF_ANTICIPATION: testing::ReferenceCard = testing::ReferenceCard {
    name: "Leyline of Anticipation",
    definition: || {
        card! {
            terms::CardDefinition::from_enchantment("Leyline of Anticipation", cost![2, U, U]);
            card_text::begin_the_game_with_it_on_the_battlefield(),
            card_text::you().cast_spells_as_though_they_had_flash(),
        }
    },
};

use crate::prelude::*;
pub const LEYLINE_OF_ANTICIPATION: testing::ReferenceCard = testing::ReferenceCard {
    name: "Leyline of Anticipation",
    definition: || {
        card! {
            logic::CardDefinition::from_enchantment("Leyline of Anticipation", cost![2, U, U]);
            begin_the_game_with_it_on_the_battlefield(),
            you().cast_spells_as_though_they_had_flash(),
        }
    },
};
// no test_usage necessary

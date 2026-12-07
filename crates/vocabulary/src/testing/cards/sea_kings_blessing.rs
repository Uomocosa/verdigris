use crate::prelude::*;
pub const SEA_KINGS_BLESSING: testing::ReferenceCard = testing::ReferenceCard {
    name: "Sea Kings' Blessing",
    definition: || {
        cards::instant("Sea Kings' Blessing", cost![U])
            .spell(target(1, creature()).become_color(terms::Color::Blue).until_end_of_turn())
    },
};
// no test_usage necessary

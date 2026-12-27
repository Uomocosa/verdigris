use crate::prelude::*;

pub const AMONKHET_RACEWAY: testing::ReferenceCard = testing::ReferenceCard {
    name: "Amonkhet Raceway",
    definition: || {
        card! {
            cards::land("Amonkhet Raceway", []);
            start_your_engines(),
            tap_add(logic::ManaType::Colorless),
            max_speed(logic::Ability::from(activated(
                tap_this(),
                target(1, creature()).gain(haste()).until_end_of_turn(),
            ))),
        }
    },
};
// no test_usage necessary

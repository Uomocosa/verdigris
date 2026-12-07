use crate::prelude::*;
pub const SECLUDED_STEPPE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Secluded Steppe",
    definition: || {
        card! {
            cards::land("Secluded Steppe", []).with_enter_tapped();
            tap_add(logic::ManaType::from(terms::Color::White)),
            cycling(cost![W]),
        }
    },
};
// no test_usage necessary

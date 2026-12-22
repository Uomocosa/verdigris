use crate::keywords;
use crate::prelude::*;

pub const CYCLONUS_THE_SABOTEUR: testing::ReferenceCard = testing::ReferenceCard {
    name: "Cyclonus, the Saboteur",
    definition: || {
        cards::double_faced(
            logic::DoubleFacedKind::Nonmodal,
            card! {
                cards::artifact_creature("Cyclonus, the Saboteur", cost![2, U, B], pt!(2, 5))
                    .supertype(terms::Supertype::Legendary)
                    .subtype(ROBOT);
                more_than_meets_the_eye(cost![5, U, B]),
                flying(),
            },
            card! {
                logic::CardDefinition::from_artifact(
                    "Cyclonus, Cybertronian Fighter",
                    cost![]
                )
                .supertype(terms::Supertype::Legendary)
                .subtype(VEHICLE)
                .power_toughness(pt!(5, 5));
                keywords::living_metal(),
                flying(),
            },
        )
    },
};
// no test_usage necessary

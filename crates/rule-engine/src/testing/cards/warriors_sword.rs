use crate::EQUIPMENT;
use crate::testing::prelude::*;
use vocabulary::WARRIOR;
use vocabulary::prelude::job_select;

pub const WARRIORS_SWORD: Card = Card {
    name: TestCardName("Warrior's Sword"),
    definition: || {
        card! {
            cards::CardDefinition::from_artifact("Warrior's Sword", cost![3, R]).subtype(EQUIPMENT);
            job_select(),
            equipped().get(pt!(3, 2)),
            equipped().becomes(WARRIOR),
            equip(cost![5]),
        }
    },
};

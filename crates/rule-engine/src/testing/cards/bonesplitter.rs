use crate::EQUIPMENT;
use crate::testing::prelude::*;

pub const BONESPLITTER: Card = Card {
    name: TestCardName("Bonesplitter"),
    definition: || {
        card! {
            cards::CardDefinition::from_artifact("Bonesplitter", cost![1]).subtype(EQUIPMENT);
            equipped().get(pt!(2, 0)),
            equip(cost![1]),
        }
    },
};

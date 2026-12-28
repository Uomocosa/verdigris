use crate::testing::prelude::*;

pub const GRAVITY_SPHERE: Card = Card {
    name: TestCardName("Gravity Sphere"),
    definition: || {
        card! {
            cards::CardDefinition::from_enchantment("Gravity Sphere", cost![2, R])
                .supertype(cards::Supertype::World);
            all(creature()).lose(flying()),
        }
    },
};

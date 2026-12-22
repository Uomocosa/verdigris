use crate::prelude::*;

pub const THE_MIND_STONE: testing::ReferenceCard = testing::ReferenceCard {
    name: "The Mind Stone",
    definition: || {
        card! {
            logic::CardDefinition::from_artifact("The Mind Stone", cost![1, W])
                .supertype(terms::Supertype::Legendary)
                .subtype(INFINITY);
            indestructible(),
            tap_add(logic::ManaType::from(terms::Color::White)),
            activated(cost![5, W] & tap_this(), harness(THIS)),
            infinity(Ability::from(at(beginning_of(END_STEP).of(YOU), |_| {
                exile(target_up_to(
                    1,
                    another_permanent() & !card_type(LAND) & controlled_by(YOU),
                ))
                .then(|created| {
                    put(created.new_object())
                        .from(EXILE)
                        .into(BATTLEFIELD.under(OWNER))
                })
            }))),
        }
    },
};
// no test_usage necessary

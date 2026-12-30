use crate::prelude::*;

pub const IDOL_OF_THE_DEEP_KING: testing::ReferenceCard = testing::ReferenceCard {
    name: "Idol of the Deep King",
    definition: || {
        cards::double_faced(
            logic::DoubleFacedKind::Nonmodal,
            card! {
                logic::CardDefinition::from_artifact("Idol of the Deep King", cost![2, R]);
                flash(),
                whenever(THIS.provided(ENTER), |_| THIS
                    .deal(damage(2))
                    .to(target(1, any_target()))),
                craft(terms::ExileMaterials::exactly(1, card_type(ARTIFACT)), cost![2, R]),
            },
            card! {
                logic::CardDefinition::from_artifact("Sovereign's Macuahuitl", cost![])
                    .subtype(EQUIPMENT);
                whenever(THIS.provided(ENTER), |_| attach(THIS)
                    .to(target(1, creature() & controlled_by(YOU)))),
                statics::equipped().get(pt!(2, 0)),
                equip(cost![2]),
            },
        )
    },
};
// no test_usage necessary

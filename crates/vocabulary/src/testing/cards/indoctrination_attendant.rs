use crate::prelude::*;
pub const INDOCTRINATION_ATTENDANT: testing::ReferenceCard = testing::ReferenceCard {
    name: "Indoctrination Attendant",
    definition: || {
        card! {
            cards::creature("Indoctrination Attendant", cost![3, W], pt!(3, 4))
                .subtype(PHYREXIAN)
                .subtype(CLERIC);
            toxic(1),
            when(THIS.provided(ENTER), |_| {
                YOU.may(
                    choose(1, another_permanent() & controlled_by(YOU))
                        .then(|chosen| put(chosen.object()).into(HAND.of(OWNER)).into())
                        & logic::Effect::from(create(1, testing::tokens::MITE_TOKEN.definition)),
                )
            }),
        }
    },
};
// no test_usage necessary

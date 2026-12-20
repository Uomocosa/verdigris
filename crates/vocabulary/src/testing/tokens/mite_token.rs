use crate::prelude;
use crate::testing;

pub const CANT_BLOCK: prelude::logic::RestrictionId =
    prelude::logic::RestrictionId::rule("111.10/mite-cant-block");

pub const MITE_TOKEN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Phyrexian Mite Token",
    definition: || {
        prelude::card! {
            prelude::cards::artifact_creature(
                "Phyrexian Mite Token",
                prelude::logic::Cost::default(),
                prelude::pt!(1, 1),
            )
            .subtype(prelude::MITE);
            prelude::toxic(1),
            prelude::terms::Continuous::new(&prelude::this(), prelude::THIS.cant(prelude::block()).per(CANT_BLOCK)),
        }
    },
};
// no test_usage necessary

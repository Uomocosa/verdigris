use crate::prelude::*;

pub const BORG_SCOUT_SPHERE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Borg Scout Sphere",
    definition: || {
        card! {
            logic::CardDefinition::from_artifact("Borg Scout Sphere", cost![2, U])
                .subtype(SPACECRAFT)
                .power_toughness(pt!(5, 5));
            when(THIS.provided(ENTER), |_| draw(1)),
            station(),
            all(artifact() & creature() & controlled_by(YOU))
                .gain(flying())
                .as_long_as(counters(CHARGE).of(THIS).is(at_least(6))),
            all(logic::Filter::source())
                .becomes_types(
                    [CREATURE],
                    [],
                    terms::BecomeTypesRetention::RetainAll,
                )
                .as_long_as(counters(CHARGE).of(THIS).is(at_least(6))),
        }
    },
};
// no test_usage necessary

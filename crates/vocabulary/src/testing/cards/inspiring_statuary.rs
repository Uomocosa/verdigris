use crate::keywords;
use crate::prelude::*;

pub const INSPIRING_STATUARY: testing::ReferenceCard = testing::ReferenceCard {
    name: "Inspiring Statuary",
    definition: || {
        card! {
            logic::CardDefinition::from_artifact("Inspiring Statuary", cost![3]);
            all(spell() & !artifact() & controlled_by(YOU)).gain(keywords::improvise()),
        }
    },
};
// no test_usage necessary

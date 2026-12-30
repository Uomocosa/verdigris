use crate::keywords;
use crate::prelude::*;
pub const SUBLIME_EXHALATION: testing::ReferenceCard = testing::ReferenceCard {
    name: "Sublime Exhalation",
    definition: || {
        cards::sorcery("Sublime Exhalation", cost![6, W])
            .keyword(keywords::undaunted())
            .spell(destroy(all(creature())))
    },
};
// no test_usage necessary

use crate::keywords;
use crate::prelude::*;
pub const REPLICATION_TECHNIQUE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Replication Technique",
    definition: || {
        cards::sorcery("Replication Technique", cost![4, U])
            .keyword(keywords::demonstrate())
            .spell(target(1, permanent() & controlled_by(YOU)).do_(create(1, copy_of(THIS)).into()))
    },
};
// no test_usage necessary

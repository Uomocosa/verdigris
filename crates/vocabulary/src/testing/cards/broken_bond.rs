use crate::prelude::*;
pub const BROKEN_BOND: testing::ReferenceCard = testing::ReferenceCard {
    name: "Broken Bond",
    definition: || {
        cards::sorcery("Broken Bond", cost![1, G]).spell(
            destroy(target(1, artifact() | enchantment())).then(|_| {
                YOU.may(
                    choose(1, land() & in_zone(HAND.of(YOU)))
                        .then(|chosen| put(chosen.object()).into(BATTLEFIELD.under(OWNER))),
                )
            }),
        )
    },
};
// no test_usage necessary

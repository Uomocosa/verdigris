use crate::prelude::*;

pub const OJUTAIS_COMMAND: testing::ReferenceCard = testing::ReferenceCard {
    name: "Ojutai's Command",
    definition: || {
        cards::instant("Ojutai's Command", cost![2, W, U]).spell(choose_two([
            put(target(
                1,
                card_type(CREATURE) & in_zone(GRAVEYARD.of(YOU)) & mana_value().is(at_most(2)),
            ))
            .from(GRAVEYARD)
            .into(BATTLEFIELD.under(OWNER))
            .into(),
            YOU.gain_life(4),
            counter(target(1, spell() & CREATURE)),
            draw(1),
        ]))
    },
};
// no test_usage necessary

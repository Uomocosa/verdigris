use crate::prelude::*;
pub const OX_OF_AGONAS: testing::ReferenceCard = testing::ReferenceCard {
    name: "Ox of Agonas",
    definition: || {
        card! {
            cards::creature("Ox of Agonas", cost![3, R, R], pt!(4, 2)).subtype(OX);
            when(THIS.provided(ENTER), |_| {
                YOU.discard(terms::Amount::Count(Box::new(
                    card() & in_zone(HAND.of(YOU)),
                ))) & YOU.draw(3)
            }),
            keywords::escape(
                pay(cost![R, R])
                    & exile(terms::Amount::Fixed(8) * logic::Filter::from_in_zone(GRAVEYARD.of(YOU))),
            ),
            keywords::escapes_with(1 * PLUS_ONE_PLUS_ONE),
        }
    },
};
// no test_usage necessary

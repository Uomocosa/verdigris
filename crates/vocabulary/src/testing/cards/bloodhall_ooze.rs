use crate::prelude::*;
pub const BLOODHALL_OOZE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Bloodhall Ooze",
    definition: || {
        card! {
            cards::creature("Bloodhall Ooze", cost![R], pt!(1, 1)).subtype(OOZE);
            at(
                beginning_of(UPKEEP)
                    .of(YOU)
                    .if_(count(permanent() & controlled_by(YOU) & logic::Filter::color(BLACK)).is(at_least(1))),
                |_| YOU.may(put_counters(1 * PLUS_ONE_PLUS_ONE).on(THIS)),
            ),
            at(
                beginning_of(UPKEEP)
                    .of(YOU)
                    .if_(count(permanent() & controlled_by(YOU) & logic::Filter::color(GREEN)).is(at_least(1))),
                |_| YOU.may(put_counters(1 * PLUS_ONE_PLUS_ONE).on(THIS)),
            ),
        }
    },
};
// no test_usage necessary

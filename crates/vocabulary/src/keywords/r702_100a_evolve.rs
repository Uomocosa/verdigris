use crate::prelude::*;

/// 702.100a
///
/// Evolve is a triggered ability. “Evolve” means “Whenever a creature you control enters, if that
/// creature’s power is greater than this creature’s power and/or that creature’s toughness is
/// greater than this creature’s toughness, put a +1/+1 counter on this creature.”
///
/// # Restates
///
/// 702.100b A creature “evolves” when one or more +1/+1 counters are put on it as a result of its
/// evolve ability resolving.
///
/// 702.100c A creature can’t have a greater power or toughness than a noncreature permanent.
///
/// 702.100d If a creature has multiple instances of evolve, each triggers separately.
#[must_use]
pub fn evolve() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities).per_instance()
}

const ID: terms::KeywordId = terms::KeywordId("702.100/evolve");

fn abilities() -> Vec<terms::Modification> {
    modifications![whenever(
        (another_creature() & controlled_by(YOU)).provided(ENTER).if_with(|entered| {
            power().of(entered.new_object()).is(greater_than(power().of(THIS)))
                | toughness().of(entered.new_object()).is(greater_than(toughness().of(THIS)))
        }),
        |_| (1 * PLUS_ONE_PLUS_ONE).on(THIS),
    )]
}

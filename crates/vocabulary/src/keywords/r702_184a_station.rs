use crate::prelude::*;

/// 702.184a Station is an activated ability.
///
/// “Station” means “Tap another untapped creature you control: Put a number of charge counters
/// on this permanent equal to the tapped creature’s power. Activate only as a sorcery.”
///
/// # See also
///
/// 721.2a “{N+}[abilities]” means “As long as this permanent has N or more charge counters on
/// it, it has [abilities].”
///
/// 721.2b “{N+}[abilities][P/T]” means “As long as this permanent has N or more charge counters
/// on it, it has [abilities] and is a creature with base power and toughness [P/T] in addition
/// to its other types.”
///
/// 721.2c While in any zone other than the battlefield, station cards do not have power or
/// toughness.
///
/// 721.4. Any ability a station card has that isn’t preceded by a station symbol is treated
/// normally. In particular, each station card has its station ability (see rule 702.184) at all
/// times. That ability may be activated regardless of how many charge counters are on it.
///
/// # Notes
///
/// 702.184b Each card printed with a station ability is known as a station card. It has a
/// nonstandard layout and includes station symbols that are themselves keyword abilities. See
/// rule 721, “Station Cards.”
///
/// 702.184c Static abilities may modify the result of a station ability by causing it to use a
/// characteristic other than the tapped creature’s power to determine the number of counters
/// placed on the permanent with the station ability. This modification is not modelled: a
/// static ability that makes a station ability count another characteristic (Tapestry Warden)
/// has no card in the pool yet, so the amount is always the tapped creature’s power. The
/// tapped creature’s power is read as the ability resolves (`Amount::TappedCreaturePower` over
/// the `TapOthersChosen` the activation recorded on the stack object, with last known
/// information if the creature has left the battlefield); a negative power puts no counters.
/// 721.2c holds the way 208.3 holds for Vehicles: the layer pass writes no `EffectivePT` for a
/// noncreature permanent, while `Characteristics` still reports the printed box off the
/// battlefield.
#[must_use]
pub fn station() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.184/station");

fn abilities() -> Vec<terms::Modification> {
    modifications![
        activated(
            logic::Cost::default() & terms::TapOthers::OneOther,
            put_counters(tapped_creature_power() * CHARGE).on(THIS),
        )
        .only_as_a_sorcery()
    ]
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::station;

    #[test]
    fn test_usage() {
        assert_eq!(station().id, terms::KeywordId("702.184/station"));
    }
}

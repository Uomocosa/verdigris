use crate::prelude::*;

/// 702.122a Crew is an activated ability of Vehicle cards.
///
/// “Crew N” means “Tap any number of other untapped creatures you control with total power N or
/// greater: This permanent becomes an artifact creature until end of turn.”
///
/// # See also
///
/// 301.7. Some artifacts have the subtype “Vehicle.” Most Vehicles have a crew ability which allows
/// them to become artifact creatures. See rule 702.122, “Crew.”
///
/// 301.7a Each Vehicle has a printed power and toughness, but it has these characteristics only if
/// it’s also a creature. See rule 208.3.
///
/// 301.7b If a Vehicle becomes a creature, it immediately has its printed power and toughness.
/// Other effects, including the effect that makes it a creature, may modify these values or set
/// them to different values.
///
/// 205.1b Some effects change an object’s card type, supertype, or subtype but specify that the
/// object retains a prior card type, supertype, or subtype. In such cases, all the object’s prior
/// card types, supertypes, and subtypes are retained. This rule applies to effects that use phrases
/// such as “in addition to its other types” or that state that something is “still a [type,
/// supertype, or subtype].” Some effects state that an object becomes an “artifact creature”; these
/// effects also allow the object to retain all of its prior card types and subtypes. Some effects
/// state that an object becomes a “[creature type or types] artifact creature”; these effects also
/// allow the object to retain all of its prior card types and subtypes other than creature types,
/// but replace any existing creature types.
///
/// # Notes
///
/// 702.122b A creature “crews a Vehicle” when it’s tapped to pay the cost to activate a Vehicle’s
/// crew ability. The tapped set is left on the stack object as `TapOthersChosen` for a future
/// becomes-crewed trigger; no card needs it yet.
///
/// 702.122c If an effect states that a creature “can’t crew Vehicles,” that creature can’t be
/// tapped to pay the crew cost of a Vehicle. The `Tap` event has no restrictions file and no card
/// says “can’t crew” yet, so this case is not modelled.
///
/// 702.122d Some Vehicles have abilities that trigger when they become crewed. “Whenever [this
/// Vehicle] becomes crewed” means “Whenever a crew ability of [this Vehicle] resolves.” If that
/// ability has an intervening “if” clause that refers to information about the creatures that
/// crewed it, it means only creatures that were tapped to pay the cost of the crew ability that
/// caused it to trigger. No becomes-crewed trigger word is built yet; `TapOthersChosen` records the
/// set it would read.
#[must_use]
pub fn crew(amount: i32) -> logic::Keyword {
    logic::Keyword::from_params(ID, terms::KeywordAmount(amount), |amount| {
        abilities(terms::TotalPower(u32::try_from(**amount).unwrap_or(0)))
    })
}

const ID: terms::KeywordId = terms::KeywordId("702.122/crew");

fn abilities(total: terms::TotalPower) -> Vec<terms::Modification> {
    modifications![activated(
        logic::Cost::default() & terms::TapOthers::TotalPower(total),
        THIS.apply(terms::Modification::Characteristic(
            terms::Layered::BecomeTypes {
                types: vec![ARTIFACT, CREATURE],
                subtypes: vec![],
                retention: terms::BecomeTypesRetention::RetainAll,
            }
        ))
        .until_end_of_turn()
    )]
}

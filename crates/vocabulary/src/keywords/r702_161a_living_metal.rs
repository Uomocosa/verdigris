use crate::events;
use crate::prelude::*;

/// 702.161a Living metal is a keyword ability found on some Vehicles. “Living metal” means
/// “During your turn, this permanent is an artifact creature in addition to its other
/// types.”
///
/// # See also
///
/// 301.7. Some artifacts have the subtype “Vehicle.” Most Vehicles have a crew ability
/// which allows them to become artifact creatures. See rule 702.122, “Crew.”
///
/// 301.7a Each Vehicle has a printed power and toughness, but it has these characteristics
/// only if it’s also a creature. See rule 208.3.
///
/// 301.7b If a Vehicle becomes a creature, it immediately has its printed power and
/// toughness. Other effects, including the effect that makes it a creature, may modify
/// these values or set them to different values.
///
/// 613.1d Layer 4: Type-changing effects are applied. These include effects that change
/// an object’s card type, subtype, and/or supertype.
///
/// 205.1b Some effects change an object’s card type, supertype, or subtype but specify
/// that the object retains a prior card type, supertype, or subtype. In such cases, all
/// the object’s prior card types, supertypes, and subtypes are retained. This rule
/// applies to effects that use phrases such as “in addition to its other types” or that
/// state that something is “still a [type, supertype, or subtype].” Some effects state
/// that an object becomes an “artifact creature”; these effects also allow the object to
/// retain all of its prior card types and subtypes. Some effects state that an object
/// becomes a “[creature type or types] artifact creature”; these effects also allow the
/// object to retain all of its prior card types and subtypes other than creature types,
/// but replace any existing creature types.
///
/// # Notes
///
/// The static ability is `all(source).becomes_types(..).as_long_as(controller is the
/// active player)`: `this()` in `card_text::statics` is `creature() & source`, which a
/// Vehicle that is not yet a creature would fail, so the filter is the bare source.
/// “During your turn” is the controller of the source being the active player
/// (`301.7b`'s printed power and toughness then apply because the layer pass keeps the
/// printed values and only writes them for a creature permanent, 208.3). The test
/// card is the back face of Optimus Prime alone, with trample; its attack ability
/// and convert are not modelled (no convert in the engine yet). At the characteristics
/// level a non-creature Vehicle still reports its printed power and toughness: "A
/// noncreature permanent has no power or toughness, even if it’s a card with a power and
/// toughness printed on it (such as a Vehicle)" (208.3) is reflected only in the
/// `EffectivePT` marker, not in `Characteristics::power_toughness`.
#[must_use]
pub fn living_metal() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.161a/living-metal");

fn abilities() -> Vec<terms::Modification> {
    modifications![
        all(logic::Filter::source())
            .becomes_types(
                [ARTIFACT, CREATURE],
                [],
                terms::BecomeTypesRetention::RetainAll
            )
            .as_long_as(active_player(
                events::AbilityContext::SPELL_OR_ABILITY.controller()
            ))
    ]
}

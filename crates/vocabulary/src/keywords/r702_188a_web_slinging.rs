use crate::prelude::*;

/// 702.188a
///
/// Web-slinging is a static ability that functions while the spell with web-slinging is on
/// the stack. “Web-slinging [cost]” means “You may cast this spell by paying [cost] and returning a
/// tapped creature you control to its owner’s hand rather than paying its mana cost.” Casting a
/// spell using its web-slinging ability follows the rules for paying alternative costs in rules
/// 601.2b and 601.2f–h.
///
/// # Notes
///
/// The cost is carried as keyword data (`terms::AlternativeCost` from the caster's hand): its mana
/// part locks in at 601.2f like any mana cost, and its `condition` must hold for the cost to be
/// offered at all, here: a tapped creature the caster controls exists. “You may cast” is the
/// caster's yes/no pick while casting, asked by `r601_2c_targets`. The creature is chosen at
/// 601.2e (the engine adds “you control” and “tapped”, as harmonize's tap part adds
/// “untapped”) and paid at 601.2h as a `MoveToZone` to its owner's hand, so a trigger on it
/// leaving the battlefield waits until the spell has finished being cast (601.2i; Scryfall
/// ruling 2025-09-19 on Spider-Man, Web-Slinger).
///
/// Deviation: the ruling that the returned creature need only be tapped when the cost is paid,
/// so a creature tapped by a mana ability during casting could be returned, is not met: the
/// choice is asked at 601.2e, before the 601.2g mana window, and the offering condition is
/// checked as the cast is proposed.
#[must_use]
pub fn web_slinging(mana: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        terms::AlternativeCost {
            id: ID,
            instance: 0,
            mana,
            parts: vec![terms::CastCostPart::return_to_hand(1, creature())],
            condition: Some(a_tapped_creature_you_control()),
            from: terms::ZoneName::Hand,
            to_graveyard_if_not_cast: false,
        },
        |_alternative_cost| Vec::new(),
    )
}

const ID: terms::KeywordId = terms::KeywordId("702.188a/web-slinging");

/// "a tapped creature you control" (702.188a), resolved against the caster.
fn a_tapped_creature_you_control() -> logic::Condition {
    count(creature() & controlled_by(YOU) & logic::Filter::from_condition(has::<terms::Tapped>()))
        .is(at_least(1))
}

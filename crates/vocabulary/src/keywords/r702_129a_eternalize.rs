use crate::prelude::*;

/// 702.129a Eternalize is an activated ability that functions while the card with eternalize is
/// in a graveyard.
///
/// “Eternalize [cost]” means “[Cost], Exile this card from your graveyard: Create a token
/// that’s a copy of this card, except it’s black, it’s 4/4, it has no mana cost, and it’s a
/// Zombie in addition to its other types. Activate only as a sorcery.”
///
/// # Notes
///
/// 707.9d When applying a copy effect that doesn’t copy a certain characteristic, retains one
/// or more original values for a certain characteristic, or provides a specific set of values
/// for a certain characteristic, any characteristic-defining ability (see rule 604.3) of the
/// object being copied that defines that characteristic is not copied. If that characteristic
/// is color, any color indicator (see rule 204) of that object is also not copied. This rule
/// does not apply to copy effects with exceptions that state the object is a certain card
/// type, supertype, and/or subtype “in addition to its other types.” In those cases, any
/// characteristic-defining ability that defines card type, supertype, and/or subtype is copied.
///
/// No fixture has a characteristic-defining ability defining power/toughness or color, so
/// this is not modelled.
#[must_use]
pub fn eternalize(cost: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(ID, cost, |cost| abilities(*cost))
}

const ID: terms::KeywordId = terms::KeywordId("702.129/eternalize");

fn abilities(cost: logic::Cost) -> Vec<terms::Modification> {
    modifications![
        activated(
            cost & exile_this(),
            creates_copy_of(1, THIS)
                .except_color(BLACK)
                .except_power_toughness(pt!(4, 4))
                .no_mana_cost()
                .in_addition_to_types(ZOMBIE)
                .into(),
        )
        .from(GRAVEYARD)
        .only_as_a_sorcery()
    ]
}

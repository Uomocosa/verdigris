use crate::prelude::*;

/// 702.128a Embalm is an activated ability that functions while the card with embalm is in a
/// graveyard.
///
/// “Embalm [cost]” means “[Cost], Exile this card from your graveyard: Create a token that’s a
/// copy of this card, except it’s white, it has no mana cost, and it’s a Zombie in addition to
/// its other types. Activate only as a sorcery.”
///
/// # Notes
///
/// 702.128b A token is “embalmed” if it’s created by a resolving embalm ability.
///
/// No card or effect reads the embalmed designation today, so the token is not stamped
/// with it.
#[must_use]
pub fn embalm(cost: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(ID, cost, |cost| abilities(*cost))
}

const ID: terms::KeywordId = terms::KeywordId("702.128/embalm");

fn abilities(cost: logic::Cost) -> Vec<terms::Modification> {
    modifications![
        activated(
            cost & exile_this(),
            creates_copy_of(1, THIS)
                .except_color(WHITE)
                .no_mana_cost()
                .in_addition_to_types(ZOMBIE)
                .into(),
        )
        .from(GRAVEYARD)
        .only_as_a_sorcery()
    ]
}

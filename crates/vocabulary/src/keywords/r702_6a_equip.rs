use crate::prelude::*;

/// 702.6a Equip is an activated ability of Equipment cards. “Equip [cost]” means “[Cost]: Attach
/// this permanent to target creature you control. Activate only as a sorcery.”
///
/// # See also
///
/// 702.6b For more information about Equipment, see rule 301, “Artifacts.”
///
/// # Notes
///
/// 702.6c Equip abilities may further restrict what creatures may be chosen as legal targets. Such
/// restrictions usually appear in the form “Equip [quality]” or “Equip [quality] creature.” These
/// equip abilities may legally target only a creature that’s controlled by the player activating
/// the ability and that has the chosen quality. Additional restrictions for an equip ability don’t
/// restrict what the Equipment may be attached to.
///
/// 702.6d If a permanent has multiple equip abilities, any of its equip abilities may be activated.
///
/// 702.6e “Equip planeswalker” is a variant of the equip ability. “Equip planeswalker [cost]” means
/// “[Cost]: Attach this permanent to target planeswalker you control as though that planeswalker
/// were a creature. Activate only as a sorcery.”
#[must_use]
pub fn equip(cost: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(ID, cost, |cost| abilities(*cost))
}

const ID: terms::KeywordId = terms::KeywordId("702.6/equip");

fn abilities(cost: logic::Cost) -> Vec<terms::Modification> {
    modifications![
        activated(
            cost,
            attach(THIS).to(target(1, creature() & controlled_by(YOU)))
        )
        .only_as_a_sorcery()
    ]
}

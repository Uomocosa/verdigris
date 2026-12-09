use crate::prelude::*;

/// 702.67a Fortify is an activated ability of Fortification cards. “Fortify [cost]” means “[Cost]:
/// Attach this Fortification to target land you control. Activate only as a sorcery.”
///
/// # See also
///
/// 702.67b For more information about Fortifications, see rule 301, “Artifacts.”
///
/// 702.67c If a Fortification has multiple instances of fortify, any of its fortify abilities may
/// be used.
///
/// # Notes
///
/// 301.6: “can be attached only to a land” is not checked. The attach system writes `Enchanting`
/// without checking the target's type (`crates/rule-engine/__rules__/r701_3_attach.rs:39-52`), the
/// same gap equip has for 301.5c. 702.67c: the activation check activates the first matching
/// ability (`crates/rule-engine/__rules__/r602_2_activate_ability.rs:129`), so a second fortify
/// instance is not reachable yet.
#[must_use]
pub fn fortify(cost: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(ID, cost, |cost| abilities(*cost))
}

const ID: terms::KeywordId = terms::KeywordId("702.67/fortify");

fn abilities(cost: logic::Cost) -> Vec<terms::Modification> {
    modifications![
        activated(
            cost,
            attach(THIS).to(target(1, land() & controlled_by(YOU)))
        )
        .only_as_a_sorcery()
    ]
}

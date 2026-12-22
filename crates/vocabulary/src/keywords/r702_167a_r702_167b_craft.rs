use crate::prelude::*;

/// 702.167a
///
/// Craft represents an activated ability. It is written as “Craft with [materials]
/// [cost],” where [materials] is a description of one or more objects. It means “[Cost], Exile
/// this permanent, Exile [materials] from among permanents you control and/or cards in your
/// graveyard: Return this card to the battlefield transformed under its owner’s control.
/// Activate only as a sorcery.”
///
/// 702.167b If an object in the [materials] of a craft ability is described using only a card
/// type or subtype without the word “card,” it refers to either a permanent on the battlefield
/// that is that type or subtype or a card in a graveyard that is that type or subtype. This is
/// an exception to rule 109.2.
///
/// # See also
///
/// 712.14a If a spell or ability puts a double-faced card onto the battlefield “transformed”
/// or “converted,” it enters the battlefield with its back face up. If a player is instructed
/// to put a card that isn’t a double-faced card onto the battlefield transformed or
/// converted, that card stays in its current zone.
///
/// # Notes
///
/// 702.167c An ability of a permanent may refer to the exiled cards used to craft it. This
/// refers to cards in exile that were exiled to pay the activation cost of the craft ability
/// that put this permanent onto the battlefield. That sentence is not modelled: the materials
/// exiled to pay this cost are not linked to the permanent they craft, so an ability that reads
/// “the exiled cards used to craft it” (for example Wretched Bonemass) has nothing to read. No card
/// in the pool that uses craft needs it today (Idol of the Deep King does not refer to them).
/// Tokens may be exiled as materials (they are permanents, 702.167b) but do not stay in exile, so
/// they could never be referred to anyway. A permanent that is not a transforming card but copies a
/// card with craft and is then crafted would stay in exile (712.14a, above; 2023-11-10 ruling);
/// today the return `put` enters it front-face-up instead, because `enter_battlefield` does not
/// check for a double-faced card — no fixture copies a permanent today
/// (`grep creates_copy_of crates/vocabulary/src/testing/cards/` finds only spells), so no
/// test reaches it. Fix: in `enter_battlefield`, when `enters_face` is set and the definition
/// is not double-faced, skip the move. Materials described with the word “card” (for example “a
/// creature card”) are read the same way as type-only descriptions today: the printed pool uses
/// only type-only descriptions for craft.
#[must_use]
pub fn craft(materials: terms::ExileMaterials, cost: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(ID, (materials, cost), |(materials, cost)| {
        abilities(materials.clone(), *cost)
    })
}

const ID: terms::KeywordId = terms::KeywordId("702.167/craft");

fn abilities(materials: terms::ExileMaterials, cost: logic::Cost) -> Vec<terms::Modification> {
    modifications![
        activated(
            terms::ActivationCost {
                mana: cost,
                permanent: None,
                self_cost: Some(exile_this()),
                tap_others: None,
                return_to_hand: None,
                exile_materials: Some(materials),
            },
            put(THIS).transformed().into(BATTLEFIELD.under(OWNER)),
        )
        .only_as_a_sorcery()
    ]
}

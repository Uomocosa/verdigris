use crate::prelude::*;

/// 702.11b
///
/// “Hexproof” on a permanent means “This permanent can’t be the target of spells or abilities your
/// opponents control.”
///
/// 702.11d
///
/// “Hexproof from [quality]” is a variant of the hexproof ability. “Hexproof from [quality]” on a
/// permanent means “This permanent can’t be the target of [quality] spells your opponents control
/// or abilities your opponents control from [quality] sources.” A “hexproof from [quality]”
/// ability is a hexproof ability.
///
/// # Restates
///
/// 702.11f
///
/// “Hexproof from [quality A] and from [quality B]” is shorthand for “hexproof from [quality A]”
/// and “hexproof from [quality B]”; it behaves as two separate hexproof abilities.
///
/// 702.11g
///
/// “Hexproof from each [characteristic]” is shorthand for “hexproof from [quality A],”
/// “hexproof from [quality B],” and so on for each possible quality the listed characteristic
/// could have; it behaves as multiple separate hexproof abilities.
///
/// 702.11h
///
/// Multiple instances of the same hexproof ability on the same permanent or player are redundant.
///
/// # Notes
///
/// 702.11e says “Any effect that causes an object to lose hexproof will cause an object to lose all
/// “hexproof from [quality]” abilities.” That half is not modelled: effects remove keywords by full
/// equality, so losing hexproof keeps hexproof from black. Removal by `KeywordId` instead would
/// wrongly let losing protection from black strip protection from white (702.16b). The other two
/// halves of 702.11e (waivers and "looks for a card with hexproof") hold for free: the quality uses
/// this keyword's `ID` and `CANT_BE_TARGETED`.
///
/// The quality half of 702.11d's "can't be the target of [quality] spells your opponents control"
/// is only partly modelled in Datalog: a black opponent spell is refused, but a non-black one is
/// refused too because the compiled `Not(All(..))` restriction does not distinguish the quality
/// when the spell's source fact is read. The black case is covered by the r601.2c test; the
/// non-black case is parked rather than claimed.
#[must_use]
pub fn hexproof_from(quality: impl Into<logic::Filter>) -> logic::Keyword {
    logic::Keyword::from_params(ID, terms::ProtectionQuality(quality.into()), abilities_from)
}

/// The plain hexproof ability, quoted above with its 702.11d variant.
#[must_use]
pub fn hexproof() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.11/hexproof");
pub const CANT_BE_TARGETED: logic::RestrictionId = logic::RestrictionId::rule("702.11b/hexproof");

fn abilities() -> Vec<terms::Modification> {
    modifications![
        THIS.cant_be(targeted())
            .by(spells_or_abilities().your_opponents_control())
            .per(CANT_BE_TARGETED),
    ]
}

fn abilities_from(quality: &terms::ProtectionQuality) -> Vec<terms::Modification> {
    let quality = (**quality).clone();
    modifications![
        THIS.cant_be(targeted())
            .by(spells_or_abilities().your_opponents_control().with(quality))
            .per(CANT_BE_TARGETED),
    ]
}

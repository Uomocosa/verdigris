use crate::prelude::*;

/// 702.5a
///
/// Enchant is a static ability, written “Enchant [object or player].” The enchant ability restricts
/// what an Aura spell can target and what an Aura can enchant.
///
/// # See also
///
/// 702.5b For more information about Auras, see rule 303, “Enchantments.”
///
/// # Notes
///
/// 702.5c If an Aura has multiple instances of enchant, all of them apply. The Aura’s target must
/// follow the restrictions from all the instances of enchant. The Aura can enchant only objects or
/// players that match all of its enchant abilities.
///
/// 702.5d Auras that can enchant a player can target and be attached to players. Such Auras can’t
/// target permanents and can’t be attached to permanents.
///
/// The two lines are the two halves of 702.5a: `THIS.targets(quality)` says what the Aura spell can
/// target (115.1b: “An Aura’s target is specified by its enchant keyword ability”), read back by
/// `CardDefinition::enchant` to ask for that target as the spell is cast (601.2c), with every
/// instance combined by `&` (702.5c). The second line is the attachment half: the Aura can’t be
/// attached to anything but `quality`, a restriction on `Attach` with the Aura as holder, read by
/// the attach rule and by 704.5m’s state-based check beside protection’s restriction on the target
/// (702.16c). 702.5d needs no line of its own: a `quality` that matches players (as in “Enchant
/// player”) matches no permanent, so both lines already refuse permanents, and a `quality` like
/// `creature()` refuses players. No test card in the pool says “Enchant player” (`grep -rn
/// "enchant(player"` over the two `testing/cards/` folders finds nothing), so that half of 702.5d
/// has no game test yet. 303.4d (“An Aura can’t enchant itself”) is not written here: it is a
/// state-based action in 704.5m’s file, not part of the enchant ability’s own text, and no Aura in
/// the pool matches itself by its quality today (every one says `enchant(creature())` and is an
/// enchantment, not a creature).
#[keyword("702.5/enchant")]
pub fn enchant(quality: logic::Filter) -> logic::Keyword {
    THIS.targets(quality);
    THIS.cant_be(attached_to()).except_by(quality).per(CANT_BE_ATTACHED)
}

pub const CANT_BE_ATTACHED: logic::RestrictionId = logic::RestrictionId::rule("702.5a/attached");

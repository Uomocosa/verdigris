use crate::prelude::*;

/// 702.113a
///
/// Awaken appears on some instants and sorceries. It represents two abilities: a
/// static ability that functions while the spell with awaken is on the stack and a spell
/// ability. “Awaken N—[cost]” means “You may pay [cost] rather than pay this spell’s mana
/// cost as you cast this spell” and “If this spell’s awaken cost was paid, put N +1/+1
/// counters on target land you control. That land becomes a 0/0 Elemental creature with
/// haste. It’s still a land.” Casting a spell using its awaken ability follows the rules
/// for paying alternative costs in rules 601.2b and 601.2f–h.
///
/// # See also
///
/// 702.113b The controller of a spell with awaken chooses the target of the awaken spell
/// ability only if that player chose to pay the spell’s awaken cost. Otherwise the spell
/// is cast as if it didn’t have that target.
///
/// # Notes
///
/// The cost is carried as keyword data (`terms::AlternativeCost`, from the caster's hand):
/// its mana part locks in at 601.2f like any mana cost. “You may pay” is the caster's
/// yes/no pick while casting, asked by `r601_2c_targets`. The spell ability is
/// `awakened_land(n)` below — the one instruction a keyword's `Modification`s cannot
/// carry, since the spell's own effect list is the card's — gated instruction by
/// instruction on `was_awakened()`, the paid marker read back from
/// `CastWithAlternativeCost`. Each instruction is its own conditional kind because a
/// conditional kind chooses its branch in the performer while its chain's follow-ups
/// still apply. The type change is layer 4 (`613.1d`), the 0/0 is layer 7b
/// (`613.4b`), haste is layer 6 and the counters land in layer 7c over the 0/0.
///
/// The land target is `only_if(was_awakened())` (702.113b, 601.2c): the 601.2b
/// announcement is known when targets are chosen at 601.2c, and a spell cast without
/// paying awaken is cast as though it did not require the land target. The card's own
/// instructions are written after the awaken instructions (the target-carrying effect
/// must head the chain), where 702.113a prints awaken last; the instructions are
/// independent.
#[must_use]
pub fn awaken(mana: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        terms::AlternativeCost::mana_only(ID, mana, terms::ZoneName::Hand),
        |_alternative_cost| abilities(),
    )
}

const ID: terms::KeywordId = terms::KeywordId("702.113a/awaken");

/// "If this spell's awaken cost was paid" (702.113a), read off this spell's paid marker.
#[must_use]
pub fn was_awakened() -> logic::Condition {
    logic::Condition::PaidAlternativeCost(ID).of(THIS)
}

/// 702.113a's spell ability: "put N +1/+1 counters on target land you control."
///
/// That land becomes a 0/0 Elemental creature with haste. It's still a land. Put first in the
/// chain it carries the spell's one target and the until-end-of-game duration (611.2a:
/// no duration is stated, so the type change lasts until the end of the game).
#[must_use]
pub fn awakened_land(counters: u32) -> logic::Effect {
    let awakened_land = target(1, land() & controlled_by(YOU)).only_if(was_awakened());
    let nothing = logic::Effect::from_kind(terms::EffectKind::Nothing);
    let awakened = was_awakened();
    let counters = logic::Lasting::from(
        card_text::put_counters(
            terms::KeywordAmount(i32::try_from(counters).unwrap_or(i32::MAX)) * PLUS_ONE_PLUS_ONE,
        )
        .to(awakened_land.clone()),
    )
    .until_end_of_game()
    .if_(awakened.clone())
    .otherwise(nothing.clone());
    let becomes = awakened_land
        .clone()
        .apply(terms::Modification::Characteristic(
            terms::Layered::BecomeTypes {
                types: vec![CREATURE],
                subtypes: vec![ELEMENTAL],
                retention: terms::BecomeTypesRetention::ReplaceCreatureSubtypes,
            },
        ))
        .until_end_of_game()
        .if_(awakened.clone())
        .otherwise(nothing.clone());
    let base = awakened_land
        .clone()
        .apply(terms::Modification::Characteristic(
            terms::Layered::SetPowerToughness {
                power: 0,
                toughness: 0,
            },
        ))
        .until_end_of_game()
        .if_(awakened.clone())
        .otherwise(nothing.clone());
    let haste = awakened_land.gain(haste()).until_end_of_game().if_(awakened).otherwise(nothing);
    counters & becomes & base & haste
}

const fn abilities() -> Vec<terms::Modification> {
    Vec::new()
}

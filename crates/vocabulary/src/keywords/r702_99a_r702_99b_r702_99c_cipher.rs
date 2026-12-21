use crate::prelude::*;

/// 702.99a
///
/// Cipher appears on some instants and sorceries. It represents two abilities. The first is a
/// spell ability that functions while the spell with cipher is on the stack. The second is a
/// static ability that functions while the card with cipher is in the exile zone. “Cipher” means
/// “If this spell is represented by a card, you may exile this card encoded on a creature you
/// control” and “For as long as this card is encoded on that creature, that creature has
/// ‘Whenever this creature deals combat damage to a player, you may copy the encoded card and
/// you may cast the copy without paying its mana cost.’”
///
/// 702.99b
///
/// The term “encoded” describes the relationship between the card with cipher while in the exile
/// zone and the creature chosen when the spell represented by that card resolves.
///
/// 702.99c
///
/// The card with cipher remains encoded on the chosen creature as long as the card with cipher
/// remains exiled and the creature remains on the battlefield. The card remains encoded on that
/// object even if it changes controller or stops being a creature, as long as it remains on the
/// battlefield.
///
/// # Notes
///
/// The first ability is the spell ability `encoded_on` below, the last instruction of the
/// spell's own effect (608.2c): no trigger, no target, and it runs before 608.2n puts the spell
/// into the graveyard, so accepting exiles the card instead. Cipher needs its own designation,
/// apart from haunting (702.55b) and “exiled with” (607.2a): several cards can be encoded on
/// one creature, and `LinkedObjects` keeps each link separate by designation.
///
/// The second ability of 702.99a is the static ability in `abilities` below: while this card
/// is in exile it gives the creature it is encoded on the granted triggered ability, read from
/// the `ENCODED` link at every moment (611.3a), so it ends when either object changes zones
/// (702.99c) with no clean-up rule. The granted ability’s effect (“you may copy the encoded
/// card and you may cast the copy without paying its mana cost”) is not modelled yet: it does
/// nothing on resolution and casting a copy of a card (707.12) is the next job. That job must
/// also carry which encoded card gave each granted ability: the two granted abilities are
/// identical clones in the creature’s characteristics, while the exiled card that granted
/// each is recorded only as the `ContinuousEffect`’s source.
///
/// “If this spell is represented by a card” (702.99a) is not modelled: a copy of a cipher spell
/// carries the same spell ability (`r707_10_copy_spell` clones the definition onto the copy),
/// so the copy is asked too, where 702.99a says only a spell represented by a card may encode.
/// No test can reach that case today: searching the test cards for `copy_spell` finds only the
/// storm, gravestorm, replicate, casualty, conspire and demonstrate keyword cards, none of
/// which has cipher, and no Fork-like fixture copies a target instant or sorcery spell. Fix: a
/// condition that reads “represented by a card” (a spell that is not a copy) in vocabulary
/// terms, gating `encoded_on`, with a red test once a card can copy Last Thoughts.
pub const ENCODED: terms::Designation = terms::Designation("702.99/encoded");

#[must_use]
pub fn cipher() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

fn abilities() -> Vec<terms::Modification> {
    let granted = whenever(
        THIS.provided(DEAL_COMBAT_DAMAGE & recipient().is_a(player())),
        |_| logic::Effect::from_kind(terms::EffectKind::Nothing),
    );
    modifications![
        terms::Continuous::new(
            &card_text::all(permanent() & linked_to(ENCODED, THIS)),
            terms::Modification::Characteristic(terms::Layered::GainAbilities(vec![
                logic::Ability::from(granted),
            ])),
        )
        .functions_in(terms::ZoneName::Exile)
    ]
}

const ID: terms::KeywordId = terms::KeywordId("702.99/cipher");

/// 702.99a's first ability: "you may exile this card encoded on a creature you control".
///
/// The spell ability of a cipher spell, appended as its last instruction: the controller
/// chooses a creature they control while the spell resolves (608.2d, chosen and not targeted,
/// so shroud, hexproof and protection do not matter), and accepting exiles the spell card
/// itself linked to that creature under [`ENCODED`] before 608.2n would put it into the
/// graveyard. With no creature to choose, the `may` cannot be accepted and is not asked
/// (608.2d: "The player can’t choose an option that’s illegal or impossible"). Resolution
/// holds the spell on the stack until the creature is chosen (`r608_2_r608_2c_resolve` holds
/// an unanswered `Choose` even when cipher is the spell's last instruction), so 608.2n runs
/// only after the exile.
#[must_use]
pub fn encoded_on() -> logic::Effect {
    YOU.may(choose(1, creature() & controlled_by(YOU)).then(|chosen| {
        exile(THIS).then(|created| linked(created.new_object(), chosen.object(), ENCODED))
    }))
    .otherwise(logic::Effect::from_kind(terms::EffectKind::Nothing))
}

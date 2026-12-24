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
/// Known bug (702.99a, “Cipher means ‘If this spell is represented by a card, you may exile this
/// card encoded on a creature you control’”): a cipher spell whose first instruction is a “you
/// may” never offers the encode choice; the first may is answered and the cipher offer is lost.
/// No card reaches it: the Scryfall cipher spells that open with “You may” (Hidden Strings:
/// “You may tap or untap target permanent, then you may tap or untap another target permanent”;
/// Arcane Heist: “You may cast target instant or sorcery card from an opponent’s graveyard”)
/// need a tap-or-untap choice and a cast from an opponent’s graveyard, which the DSL cannot write.
/// No red test is possible; expected: the encode offer is made after the spell’s instructions in
/// the order written (608.2c).
///
/// The second ability of 702.99a is the static ability in `abilities` below: while this card
/// is in exile it gives the creature it is encoded on the granted triggered ability, read from
/// the `ENCODED` link at every moment (611.3a), so it ends when either object changes zones
/// (702.99c) with no clean-up rule. The granted ability copies the encoded card that gave it
/// ([`ENCODED_CARD`], substituted with that card when the continuous effect is read into the
/// creature’s characteristics) and then casts the copy without paying its mana cost (707.12:
/// the copy is created in exile, the same zone the encoded card is in, and cast while the
/// granted ability resolves; through the shared cast-during-resolution path the second "may"
/// is that path’s offer, with 601.2a–i following it). If the encoded card has left exile
/// before the granted ability resolves, there is nothing to copy (608.2h) and no "may" is
/// offered. A copy of a permanent spell cast this way is not modelled as becoming a token
/// (707.10f is in the static ability’s rule file, `r704_5e_copy_outside_stack`); cipher
/// appears only on instants and sorceries (702.99a).
pub const ENCODED: terms::Designation = terms::Designation("702.99/encoded");

/// The encoded card a granted ability copies: the granting card, substituted for this
/// placeholder when characteristics are read from continuous effects (608.2h).
pub const ENCODED_CARD: terms::ArgRef = terms::ArgRef::Entity(bevy::prelude::Entity::PLACEHOLDER);

#[must_use]
pub fn cipher() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

fn abilities() -> Vec<terms::Modification> {
    let granted = whenever(
        THIS.provided(DEAL_COMBAT_DAMAGE & recipient().is_a(player())),
        |_| YOU.may(copy_card(ENCODED_CARD)).then(cast_without_paying),
    );
    modifications![
        spell_ability(encoded_on()),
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
/// graveyard. Only a spell represented by a card may encode (108.2): a copy of a spell
/// (707.10) or a cast copy of a card (707.12) is not represented by a card, so the choice is
/// not offered for it. With no creature to choose, the `may` cannot be accepted and is not asked
/// (608.2d: "The player can’t choose an option that’s illegal or impossible"). Resolution
/// holds the spell on the stack until the creature is chosen (`r608_2_r608_2c_resolve` holds
/// an unanswered `Choose` even when cipher is the spell's last instruction), so 608.2n runs
/// only after the exile.
#[must_use]
pub fn encoded_on() -> logic::Effect {
    let encode = choose(1, creature() & controlled_by(YOU))
        .then(|chosen| exile(THIS).then(|created| linked(created, chosen.object(), ENCODED)));
    YOU.may(
        encode
            .if_(represented_by_card().of(THIS))
            .otherwise(logic::Effect::from_kind(terms::EffectKind::Nothing)),
    )
    .otherwise(logic::Effect::from_kind(terms::EffectKind::Nothing))
}

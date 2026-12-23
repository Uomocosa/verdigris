use crate::events;
use crate::prelude::*;

/// 702.133a
///
/// Jump-start appears on some instants and sorceries. It represents two static abilities: one that
/// functions while the card is in a player’s graveyard and another that functions while the card
/// is on the stack. “Jump-start” means “You may cast this card from your graveyard if the
/// resulting spell is an instant or sorcery spell by discarding a card as an additional cost to
/// cast it” and “If this spell was cast using its jump-start ability, exile this card instead of
/// putting it anywhere else any time it would leave the stack.” Casting a spell using its
/// jump-start ability follows the rules for paying additional costs in rules 601.2b and 601.2f–h.
///
/// # Notes
///
/// v1 models the first static ability (the graveyard-cast permission) as a waiver on
/// `events::cast::NOT_IN_HAND` when the spell is in its caster's graveyard and is an instant or
/// sorcery. The discard is carried as keyword data (`terms::AlternativeCost` with one
/// `CastCostPart::Discard`) and chosen and paid at 601.2c/601.2h like escape's parts
/// (702.138a). The second static ability is a stack replacement: if jump-start was paid, the
/// spell is exiled instead of being put anywhere else when it would leave the stack (P6-4).
///
/// Difference from the CR: 702.133a says “by discarding a card as an additional cost to cast
/// it” and that casting with jump-start follows the rules for paying additional costs, but v1
/// carries it as an alternative cost (118.9: a cost its controller may pay rather than paying
/// the spell's mana cost) with `mana` set to the card's own mana cost at the call site, because
/// `alternative_cast_cost_from` is the only graveyard-cost path the engine reads. The observable
/// payment is the same (mana cost plus discard a card, 601.2f); what differs is the kind of cost
/// it is recorded as, so cost-increasing/reducing effects that distinguish additional from
/// alternative costs would miss it (601.2f).
///
/// An announced `CastForm::Alternative(702.133a/jump-start)` (601.2b “announces their
/// intentions to pay ... alternative cost”) is recorded on the spell in `r601_2a` and
/// `r601_2c` takes exactly that cost; an `Alternative` naming a keyword with no cost
/// usable from the card's zone is refused there. Legality turns on the announced
/// form (601.3e): a `CastForm::Normal` cast from the graveyard is refused in `r601_2a`
/// (only the jump-start cost allows casting from there), so the zone inference in
/// `r601_2c` no longer casts a graveyard spell for its jump-start cost; an announced
/// form selects its cost by keyword id when a card has two usable from one zone
/// (flashback + jump-start).
#[must_use]
pub fn jump_start(mana: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        terms::AlternativeCost {
            id: ID,
            mana,
            parts: vec![terms::CastCostPart::discard_from_hand(1)],
            condition: None,
            from: terms::ZoneName::Graveyard,
            to_graveyard_if_not_cast: false,
        },
        |_alternative_cost| abilities(),
    )
}

const ID: terms::KeywordId = terms::KeywordId("702.133a/jump-start");

fn abilities() -> Vec<terms::Modification> {
    modifications![
        THIS.may_be_cast_from(GRAVEYARD).if_(
            events::Cast::SPELL.is_a(terms::CardType::Instant)
                | events::Cast::SPELL.is_a(terms::CardType::Sorcery)
        ),
        // 702.133a: "If this spell was cast using its jump-start ability, exile this card instead
        // of putting it anywhere else any time it would leave the stack."
        if_(THIS)
            .would(leave(STACK) & !put_into(EXILE))
            .when(cost(ID).was_paid())
            .instead(exile(THIS))
            .modification,
    ]
}

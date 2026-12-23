use crate::events;
use crate::prelude::*;

/// 702.34a
///
/// Flashback appears on some instants and sorceries. It represents two static abilities: one that
/// functions while the card is in a player’s graveyard and another that functions while the card
/// is on the stack. “Flashback [cost]” means “You may cast this card from your graveyard if the
/// resulting spell is an instant or sorcery spell by paying [cost] rather than paying its mana
/// cost” and “If the flashback cost was paid, exile this card instead of putting it anywhere else
/// any time it would leave the stack.” Casting a spell using its flashback ability follows the
/// rules for paying alternative costs in rules 601.2b and 601.2f–h.
///
/// # Notes
///
/// v1 models the first static ability (the graveyard-cast permission) as a waiver on
/// `events::cast::NOT_IN_HAND` when the spell is in its caster's graveyard and is an instant or
/// sorcery. The alternative cost is carried as keyword data (`terms::AlternativeCost`) and read by
/// Rust at cost lock-in when the spell is cast from its `from` zone (P6-3). The second static
/// ability is a stack replacement: if flashback cost was paid, the spell is exiled instead of
/// being put anywhere else when it would leave the stack (P6-4).
///
/// An announced `CastForm::Alternative(702.34a/flashback)` (601.2b “announces their
/// intentions to pay ... alternative cost”) is recorded on the spell in `r601_2a` and
/// `r601_2c` takes exactly that cost; an `Alternative` naming a keyword with no cost
/// usable from the card's zone is refused there. Legality turns on the announced
/// form (601.3e): a `CastForm::Normal` cast from the graveyard is refused in `r601_2a`
/// (only the flashback cost allows casting from there), so the zone inference in
/// `r601_2c` no longer casts a graveyard spell for its flashback cost; an announced
/// form selects its cost by keyword id when a card has two usable from one zone
/// (flashback + escape, 702.138a).
#[must_use]
pub fn flashback(cost: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        terms::AlternativeCost::mana_only(ID, cost, terms::ZoneName::Graveyard),
        |_alternative_cost| abilities(),
    )
}

const ID: terms::KeywordId = terms::KeywordId("702.34a/flashback");

fn abilities() -> Vec<terms::Modification> {
    modifications![
        THIS.may_be_cast_from(GRAVEYARD).if_(
            events::Cast::SPELL.is_a(terms::CardType::Instant)
                | events::Cast::SPELL.is_a(terms::CardType::Sorcery)
        ),
        // 702.34a: "If the flashback cost was paid, exile this card instead of putting it
        // anywhere else any time it would leave the stack."
        if_(THIS)
            .would(leave(STACK) & !put_into(EXILE))
            .when(cost(ID).was_paid())
            .instead(exile(THIS))
            .modification,
    ]
}

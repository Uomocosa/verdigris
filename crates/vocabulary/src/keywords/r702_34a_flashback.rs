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
/// v1 infers the flashback cost whenever the card is cast from a graveyard; 601.2b
/// “announces their intentions to pay ... alternative cost” needs an explicit alternative-cost
/// field on `Action::Cast` (planned follow-up, it touches the UI branch). A card with two
/// alternative costs usable from one zone (flashback + escape, 702.138a) would be mis-modelled
/// until then: `alternative_cast_cost_from` takes the first match.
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
    vec![
        terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::Restriction(events::cast::NOT_IN_HAND),
            change: terms::Change::Allow {
                holder: events::Cast::SPELL.into(),
                when: events::Cast::SPELL.is_in(GRAVEYARD.of(events::Cast::CASTER))
                    & (events::Cast::SPELL.is_a(terms::CardType::Instant)
                        | events::Cast::SPELL.is_a(terms::CardType::Sorcery)),
            },
        }),
        // 702.34a: "If the flashback cost was paid, exile this card instead of putting it
        // anywhere else any time it would leave the stack."
        terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::event::<events::MoveToZone>(),
            change: terms::Change::Instead {
                holder: events::MoveToZone::OBJECT.into(),
                when: (logic::Condition::from(crate::MOVE_TO_ZONE).of(events::MoveToZone::OBJECT))
                    & logic::Condition::ZoneIs(terms::ZoneName::Stack).of(events::MoveToZone::FROM)
                    & !logic::Condition::ZoneIs(terms::ZoneName::Exile).of(events::MoveToZone::TO)
                    & logic::Condition::PaidAlternativeCost(ID).of(events::MoveToZone::OBJECT),
                then: terms::Then::Effects(vec![events::MoveToZone::OBJECT.exile()]),
            },
        }),
    ]
}

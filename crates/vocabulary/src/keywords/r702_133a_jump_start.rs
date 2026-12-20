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
/// usable from the card's zone is refused there. `CastForm::Normal` casts still infer
/// the jump-start cost from the graveyard in `r601_2c`, which differs from 601.2b: “the
/// player announces their intentions to pay any or all of those costs” as the cast
/// begins, so legality does not yet turn on the announced form (601.3e, a following
/// job). A `Normal` cast of a card with two costs usable from one zone (flashback +
/// jump-start) would still take the first match there; an announced form selects its
/// cost by keyword id.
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
        },
        |_alternative_cost| abilities(),
    )
}

const ID: terms::KeywordId = terms::KeywordId("702.133a/jump-start");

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
        // 702.133a: "If this spell was cast using its jump-start ability, exile this card instead
        // of putting it anywhere else any time it would leave the stack."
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

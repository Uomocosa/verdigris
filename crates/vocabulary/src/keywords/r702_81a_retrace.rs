use crate::events;
use crate::prelude::*;

/// 702.81a
///
/// Retrace is a static ability that functions while the card with retrace is in a player’s
/// graveyard. “Retrace” means “You may cast this card from your graveyard by discarding a land
/// card as an additional cost to cast it.” Casting a spell using its retrace ability follows the
/// rules for paying additional costs in rules 601.2b and 601.2f–h.
///
/// # Notes
///
/// v1 models the static ability (the graveyard-cast permission) as a waiver on
/// `events::cast::NOT_IN_HAND` when the spell is in its caster's graveyard, with no
/// instant-or-sorcery limit (702.81a has none). The discard is carried as keyword data
/// (`terms::AlternativeCost` with one `CastCostPart::Discard` filtered to land cards) and chosen
/// and paid at 601.2c/601.2h like jump-start's part (702.133a). Unlike jump-start and flashback
/// there is no second stack ability: nothing replaces the spell leaving the stack, so it goes
/// to its owner's graveyard as usual and can be retraced again.
///
/// Difference from the CR: 702.81a says “by discarding a land card as an additional cost to
/// cast it” and that casting with retrace follows the rules for paying additional costs, but v1
/// carries it as an alternative cost (118.9: a cost its controller may pay rather than paying
/// the spell's mana cost) with `mana` set to the card's own mana cost at the call site, because
/// `alternative_cast_cost_from` is the only graveyard-cost path the engine reads. The observable
/// payment is the same (mana cost plus discard a land card, 601.2f); what differs is the kind of
/// cost it is recorded as, so cost-increasing/reducing effects that distinguish additional from
/// alternative costs would miss it (601.2f).
///
/// An announced `CastForm::Alternative(702.81a/retrace)` (601.2b “announces their
/// intentions to pay ... alternative cost”) is recorded on the spell in `r601_2a` and
/// `r601_2c` takes exactly that cost; an `Alternative` naming a keyword with no cost
/// usable from the card's zone is refused there. `CastForm::Normal` casts still infer
/// the retrace cost from the graveyard in `r601_2c`, which differs from 601.2b: “the
/// player announces their intentions to pay any or all of those costs” as the cast
/// begins, so legality does not yet turn on the announced form (601.3e, a following
/// job). A `Normal` cast of a card with two costs usable from one zone (flashback +
/// retrace) would still take the first match there; an announced form selects its cost
/// by keyword id.
#[must_use]
pub fn retrace(mana: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        terms::AlternativeCost {
            id: ID,
            mana,
            parts: vec![terms::CastCostPart::discard_land_from_hand(1)],
            condition: None,
            from: terms::ZoneName::Graveyard,
        },
        |_alternative_cost| abilities(),
    )
}

const ID: terms::KeywordId = terms::KeywordId("702.81a/retrace");

fn abilities() -> Vec<terms::Modification> {
    vec![terms::Modification::Rule(terms::RuleChange {
        target: terms::Target::Restriction(events::cast::NOT_IN_HAND),
        change: terms::Change::Allow {
            holder: events::Cast::SPELL.into(),
            when: events::Cast::SPELL.is_in(GRAVEYARD.of(events::Cast::CASTER)),
        },
    })]
}

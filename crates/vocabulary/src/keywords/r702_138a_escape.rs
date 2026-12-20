use crate::events;
use crate::prelude::*;

/// 702.138a
///
/// Escape represents a static ability that functions while the card with escape is in a player’s
/// graveyard. “Escape [cost]” means “You may cast this card from your graveyard by paying [cost]
/// rather than paying its mana cost.” Casting a spell using its escape ability follows the rules
/// for paying alternative costs in rules 601.2b and 601.2f–h.
///
/// # Notes
///
/// Like flashback (702.34a), the permission is a waiver on `events::cast::NOT_IN_HAND` while the
/// spell is in its caster's graveyard, with no instant-or-sorcery limit: escape appears on
/// permanents too. The cost is carried as keyword data (`terms::AlternativeCost`): its mana part
/// locks in at 601.2f and its non-mana parts (702.138a "Exile eight other cards from your
/// graveyard") are chosen and paid at 601.2h. Casting with escape follows the rules for paying
/// alternative costs in rules 601.2b and 601.2f–h.
///
/// Unlike flashback there is no second stack ability: nothing replaces the spell leaving the
/// stack, it stays on the stack (702.138d) and enters as a new object (400.7a).
///
/// Legality turns on the announced form (601.3e): a `CastForm::Normal` cast from the
/// graveyard is refused in `r601_2a` (only the alternative cost allows casting from
/// there), while an announced `CastForm::Alternative(702.138a/escape)` is recorded on the spell
/// and taken exactly in `r601_2c`, never re-asked (601.2b).
#[must_use]
pub fn escape(mana: logic::Cost, parts: Vec<terms::CastCostPart>) -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        terms::AlternativeCost {
            id: ID,
            mana,
            parts,
            condition: None,
            from: terms::ZoneName::Graveyard,
        },
        |_alternative_cost| abilities(),
    )
}

/// 702.138c
///
/// An ability that reads “[This permanent] escapes with [one or more of a kind of counter]” means
/// “If this permanent escaped, it enters with [those counters]” That ability may have a triggered
/// ability linked to it that triggers “When it enters this way.” (See rule 603.11.) Such a
/// triggered ability triggers when that permanent enters the battlefield after its replacement
/// effect was applied, even if that replacement effect had no effect.
///
/// # Notes
///
/// The builder for a card's own "escapes with [amount]" ability (Ox of Agonas): an enters-with
/// replacement that applies only when this permanent's spell was cast with escape, read back from
/// `CastWithAlternativeCost` via `PaidAlternativeCost`.
#[must_use]
pub fn escapes_with(amount: terms::CounterAmount) -> terms::Replacement {
    enters_with(amount)
        .if_(logic::Condition::PaidAlternativeCost(ID).of(events::MoveToZone::OBJECT))
}

const ID: terms::KeywordId = terms::KeywordId("702.138a/escape");

fn abilities() -> Vec<terms::Modification> {
    vec![terms::Modification::Rule(terms::RuleChange {
        target: terms::Target::Restriction(events::cast::NOT_IN_HAND),
        change: terms::Change::Allow {
            holder: events::Cast::SPELL.into(),
            when: events::Cast::SPELL.is_in(GRAVEYARD.of(events::Cast::CASTER)),
        },
    })]
}

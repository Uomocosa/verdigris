use crate::events;
use crate::prelude::*;

/// 702.187a Mayhem is a static ability that functions while the card with mayhem is in a player’s
/// graveyard.
///
/// 702.187b “Mayhem [cost]” means “As long as you discarded this card this turn, you may cast it
/// from your graveyard by paying [cost] rather than paying its mana cost.” Casting a spell using
/// its mayhem ability follows the rules for paying alternative costs in rules 601.2b and 601.2f–h.
///
/// # See also
///
/// 702.187c “Mayhem” without a cost means “You may play this card from your graveyard if you
/// discarded it this turn.”
///
/// # Notes
///
/// The graveyard permission is a waiver on `events::cast::NOT_IN_HAND` while the spell is in its
/// caster's graveyard and this card was discarded this turn (the escape shape, 702.138a). The
/// cost is carried as keyword data
/// (`terms::AlternativeCost` from the graveyard); its `condition` must hold for the cost to be
/// offered at all, and says this card was discarded this turn: a `Discard` event in this turn's
/// history (`happened(DISCARD).at(CARDS).this_turn()`) whose discarded cards include the spell
/// being cast (`events::Cast::SPELL`). “You may cast” is the caster's yes/no pick while casting,
/// asked by `r601_2c_targets`.
///
/// Deviation: 702.187c (““Mayhem” without a cost means “You may play this card from your
/// graveyard if you discarded it this turn.””) is not modelled: no no-cost mayhem card is a
/// fixture yet, and playing a land from the graveyard needs its own permission.
///
/// Legality turns on the announced form (601.3e): a `CastForm::Normal` cast from the
/// graveyard is refused in `r601_2a` (only the alternative cost allows casting from
/// there), while an announced `CastForm::Alternative(702.187a/mayhem)` is recorded on the spell
/// and taken exactly in `r601_2c`, never re-asked (601.2b).
#[must_use]
pub fn mayhem(mana: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        terms::AlternativeCost {
            id: ID,
            mana,
            parts: Vec::new(),
            condition: Some(discarded_this_turn()),
            from: terms::ZoneName::Graveyard,
        },
        |_alternative_cost| abilities(),
    )
}

const ID: terms::KeywordId = terms::KeywordId("702.187a/mayhem");

/// "you discarded this card this turn" (702.187b), asked of the casting event: a `Discard` in
/// this turn's history (701.9a) whose `CARDS` include the spell (`events::Cast::SPELL`).
fn discarded_this_turn() -> logic::Condition {
    happened(DISCARD).at(events::Discard::CARDS).this_turn().of(events::Cast::SPELL)
}

fn abilities() -> Vec<terms::Modification> {
    vec![terms::Modification::Rule(terms::RuleChange {
        target: terms::Target::Restriction(events::cast::NOT_IN_HAND),
        change: terms::Change::Allow {
            holder: events::Cast::SPELL.into(),
            when: events::Cast::SPELL.is_in(GRAVEYARD.of(events::Cast::CASTER))
                & discarded_this_turn(),
        },
    })]
}

use crate::events;
use crate::prelude::*;

/// 702.180a
///
/// Harmonize represents three static abilities: one that functions while the card is in a player’s
/// graveyard and two that function while the spell with harmonize is on the stack. “Harmonize
/// [cost]” means “You may cast this card from your graveyard by paying [cost] and tapping up to
/// one untapped creature you control rather than paying this spell’s mana cost,” “If you cast this
/// spell using its harmonize ability, its total cost is reduced by an amount of generic mana equal
/// to the tapped creature’s power,” and “If the harmonize cost was paid, exile this card instead of
/// putting it anywhere else any time it would leave the stack.” Casting a spell using its harmonize
/// ability follows the rules for paying alternative costs in rules 601.2b and 601.2f–h.
///
/// # See also
///
/// 702.180b You choose which creature to tap as you choose to pay a spell’s harmonize cost (see
/// rule 601.2b), and then tap that creature as you pay the total cost.
///
/// # Notes
///
/// The graveyard permission is a waiver on `events::cast::NOT_IN_HAND` while the spell is in its
/// caster's graveyard (the escape shape, 702.138a). The cost is carried as keyword data
/// (`terms::AlternativeCost` from the graveyard) with one `CastCostPart::Tap` part: the
/// creature is chosen and tapped at 601.2e, before the 601.2g mana window, and taking the chosen
/// creature lowers the spell's generic mana by its current power when the cost is taken at 601.2h.
/// The third static ability is the flashback stack replacement (702.34a): if the harmonize cost was
/// paid, the spell is exiled instead of being put anywhere else when it would leave the stack.
///
/// Legality turns on the announced form (601.3e): a `CastForm::Normal` cast from the
/// graveyard is refused in `r601_2a` (only the alternative cost allows casting from
/// there), while an announced `CastForm::Alternative(702.180a/harmonize)` is recorded on the spell
/// and taken exactly in `r601_2c`, never re-asked (601.2b).
#[must_use]
pub fn harmonize(mana: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        terms::AlternativeCost {
            id: ID,
            mana,
            parts: vec![terms::CastCostPart::tap_up_to(1, creature())],
            condition: None,
            from: terms::ZoneName::Graveyard,
        },
        |_alternative_cost| abilities(),
    )
}

const ID: terms::KeywordId = terms::KeywordId("702.180a/harmonize");

fn abilities() -> Vec<terms::Modification> {
    vec![
        terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::Restriction(events::cast::NOT_IN_HAND),
            change: terms::Change::Allow {
                holder: events::Cast::SPELL.into(),
                when: events::Cast::SPELL.is_in(GRAVEYARD.of(events::Cast::CASTER)),
            },
        }),
        // 702.180a: "If the harmonize cost was paid, exile this card instead of putting it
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

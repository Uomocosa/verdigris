use crate::events;
use crate::prelude::*;

/// 702.27a
///
/// Buyback appears on some instants and sorceries. It represents two static abilities that
/// function while the spell is on the stack. “Buyback [cost]” means “You may pay an additional
/// [cost] as you cast this spell” and “If the buyback cost was paid, put this spell into its
/// owner’s hand instead of into that player’s graveyard as it resolves.” Paying a spell’s buyback
/// cost follows the rules for paying additional costs in rules 601.2b and 601.2f–h.
///
/// # Notes
///
/// The cost is carried as keyword data (`terms::AdditionalCost`), like kicker (702.33a). The
/// second static ability is a stack replacement in the flashback shape (702.34a): if the
/// buyback cost was paid, the spell is put into its owner's hand instead of a graveyard as
/// it resolves, read back from the spell's paid marker by `Condition::PaidAdditionalCost`.
#[must_use]
pub fn buyback(mana: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        terms::AdditionalCost::mana_only(ID, mana, false),
        |_additional_cost| abilities(),
    )
}

const ID: terms::KeywordId = terms::KeywordId("702.27a/buyback");

fn abilities() -> Vec<terms::Modification> {
    vec![terms::Modification::Rule(terms::RuleChange {
        target: terms::Target::event::<events::MoveToZone>(),
        change: terms::Change::Instead {
            holder: events::MoveToZone::OBJECT.into(),
            when: (logic::Condition::from(crate::MOVE_TO_ZONE).of(events::MoveToZone::OBJECT))
                & logic::Condition::ZoneIs(terms::ZoneName::Stack).of(events::MoveToZone::FROM)
                & logic::Condition::ZoneIs(terms::ZoneName::Graveyard).of(events::MoveToZone::TO)
                & logic::Condition::PaidAdditionalCost(ID).of(events::MoveToZone::OBJECT),
            then: terms::Then::Effects(vec![
                put(terms::ArgRef::Arg(events::MoveToZone::OBJECT)).into(HAND.of(OWNER)),
            ]),
        },
    })]
}

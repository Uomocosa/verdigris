use crate::prelude::*;

/// 702.35a
///
/// Madness is a keyword that represents two abilities. The first is a static ability that
/// functions while the card with madness is in a player’s hand. The second is a triggered
/// ability that functions when the first ability is applied. “Madness [cost]” means “If a
/// player would discard this card, that player discards it, but exiles it instead of putting
/// it into their graveyard” and “When this card is exiled this way, its owner may cast it by
/// paying [cost] rather than paying its mana cost. If that player doesn’t, they put this card
/// into their graveyard.”
///
/// # See also
///
/// 702.35b Casting a spell using its madness ability follows the rules for paying alternative
/// costs in rules 601.2b and 601.2f–h.
///
/// 702.35c After resolving a madness triggered ability, if the exiled card wasn’t cast and was
/// moved to a public zone, effects referencing the discarded card can find that card. See
/// rule 400.7k.
///
/// # Notes
///
/// The “may cast it” is asked by the cast-during-resolution handler (608.2g): accepting
/// proposes the cast for the madness cost, declining reports the card not cast. What puts
/// the card into its owner's graveyard when it was not cast is the madness rule file
/// (`r702_35a_madness` in the rule engine), which reads that outcome: this keyword only
/// announces the cast attempt.
///
/// 702.35c is not implemented either: “After resolving a madness triggered ability, if the
/// exiled card wasn’t cast and was moved to a public zone, effects referencing the discarded
/// card can find that card. See rule 400.7k.” Only the trigger’s own `new_object()` finds
/// the card while it resolves; an effect referencing the discarded card after the trigger
/// has resolved cannot find it.
#[must_use]
pub fn madness(cost: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(ID, cost, |cost| abilities(*cost))
}

const ID: terms::KeywordId = terms::KeywordId("702.35a/madness");

/// 702.35a: exiled by madness’s static ability, not by any other effect.
pub const MADNESS_EXILED: terms::Designation = terms::Designation("702.35a/madness-exiled");

fn abilities(cost: logic::Cost) -> Vec<terms::Modification> {
    modifications![
        if_(THIS)
            .would(PUT_INTO_GRAVEYARD)
            .when(
                zone_is(terms::ZoneName::Hand).of(events::MoveToZone::FROM)
                    & logic::Condition::CausedBy(events::Discard::ID)
            )
            .instead(
                exile(THIS)
                    .then(|created| becomes(MADNESS_EXILED).object_from(created.new_object()))
            )
            .functions_in(terms::ZoneName::Hand),
        when(
            THIS.provided(
                MOVE_TO_ZONE & zone_is(terms::ZoneName::Exile).of(events::MoveToZone::TO)
            ),
            move |moved| {
                cast_for(terms::AlternativeCost::mana_only(
                    ID,
                    cost,
                    terms::ZoneName::Exile,
                ))
                .object_from(moved.new_object())
            }
        ),
    ]
}

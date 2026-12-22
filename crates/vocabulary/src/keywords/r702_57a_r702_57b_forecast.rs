use crate::prelude::*;

/// 702.57a A forecast ability is a special kind of activated ability that can be activated only
/// from a player’s hand. It’s written “Forecast — [Activated ability].”
///
/// 702.57b A forecast ability may be activated only during the upkeep step of the card’s owner and
/// only once each turn. The controller of the forecast ability reveals the card with that ability
/// from their hand as the ability is activated. That player plays with that card revealed in their
/// hand until it leaves the player’s hand or until a step or phase that isn’t an upkeep step
/// begins, whichever comes first.
///
/// # Notes
///
/// 702.57b's "plays with that card revealed in their hand" is not modelled: the engine has no
/// hidden information. 701.20b "Revealing a card doesn't cause it to leave the zone it's in", so
/// paying `reveal_this()` changes no state; 601.2h logs the payment at target `verdigris::701.20a`.
/// "The card's owner" is `AbilityContext::SPELL_OR_ABILITY.owner()`: activation instructions are
/// evaluated against that context, which has no `MoveToZone::OBJECT` argument for bare `OWNER`.
#[must_use]
pub fn forecast(
    cost: impl Into<terms::ActivationCost>,
    effect: impl Into<logic::Effect>,
) -> logic::Keyword {
    let (cost, effect) = (cost.into(), effect.into());
    logic::Keyword::from_params(ID, (cost, effect), |(cost, effect)| {
        abilities(cost.clone(), effect.clone())
    })
}

const ID: terms::KeywordId = terms::KeywordId("702.57/forecast");

fn abilities(cost: terms::ActivationCost, effect: logic::Effect) -> Vec<terms::Modification> {
    modifications![
        activated(cost, effect)
            .from(HAND)
            .only_if(
                step_is(UPKEEP) & active_player(events::AbilityContext::SPELL_OR_ABILITY.owner())
            )
            .only_once_each_turn()
    ]
}

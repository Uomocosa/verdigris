use crate::prelude::*;

/// 702.177a An exhaust ability is a special kind of activated ability. “Exhaust — [Cost]:
/// [Effect]” means “[Cost]: [Effect]. Activate only once.”
///
/// # See also
///
/// 702.177b An effect may allow you to take an action as long as you haven’t activated an exhaust
/// ability this turn. Such an effect allows that action only if you haven’t begun to activate an
/// exhaust ability this turn.
///
/// # Notes
///
/// 702.177b is not modelled: only completed activations are recorded (no `Attempt<Activate>`), and
/// no card here refers to exhaust. 400.7: a permanent that leaves and returns is a new object, and
/// its activation history is keyed by the new entity.
#[must_use]
pub fn exhaust(cost: logic::Cost, effect: impl Into<logic::Effect>) -> logic::Keyword {
    let effect = effect.into();
    logic::Keyword::from_params(ID, (cost, effect), |(cost, effect)| {
        abilities(*cost, effect.clone())
    })
}

const ID: terms::KeywordId = terms::KeywordId("702.177/exhaust");

fn abilities(cost: logic::Cost, effect: logic::Effect) -> Vec<terms::Modification> {
    modifications![activated(cost, effect).only_once()]
}

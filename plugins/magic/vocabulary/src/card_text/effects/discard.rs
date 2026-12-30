use crate::logic;
use crate::terms;

#[must_use]
pub fn discard(what: impl Into<terms::Discarded>) -> logic::CostOrEffect {
    let what = what.into();
    let effect = logic::Effect {
        kind: terms::EffectKind::Discard(what.amount()),
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    };
    if let terms::Discarded::These(subject) = &what {
        return if subject.is_this() {
            logic::CostOrEffect::new(effect, logic::Cost::from(terms::SelfCost::Discard))
        } else {
            logic::CostOrEffect::effect_only(effect)
        };
    }
    match what.fixed_count() {
        Some(count) => logic::CostOrEffect::new(
            effect,
            logic::Cost {
                mana: logic::Mana::default(),
                parts: vec![terms::CostPart::Discard {
                    count,
                    filter: what.filter(),
                }],
            },
        ),
        None => logic::CostOrEffect::effect_only(effect),
    }
}

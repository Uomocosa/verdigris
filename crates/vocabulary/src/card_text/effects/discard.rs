use crate::logic;
use crate::terms;

#[must_use]
pub fn discard(what: impl Into<terms::Discarded>) -> logic::CostOrEffect {
    let what = what.into();
    if let terms::Discarded::These(subject) = &what {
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
        let action = if subject.is_this() {
            let mut action = logic::CostOrEffect::new(effect, logic::CostExpr::default());
            action.self_cost = Some(terms::SelfCost::Discard);
            action
        } else {
            logic::CostOrEffect::new(effect, logic::CostExpr::unpayable())
        };
        return action;
    }
    let cost =
        what.fixed_count().map_or_else(logic::CostExpr::unpayable, |count| logic::CostExpr {
            mana: logic::Cost::default(),
            parts: vec![terms::CastCostPart::Discard {
                count,
                filter: what.filter(),
            }],
        });
    logic::CostOrEffect::new(
        logic::Effect {
            kind: terms::EffectKind::Discard(what.amount()),
            follow_ups: [None, None, None, None],
            then: None,
            duration: terms::Duration::Instant,
            target: None,
            affected: None,
            may: None,
            object: None,
        },
        cost,
    )
}

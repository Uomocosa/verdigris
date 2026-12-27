use crate::logic;
use crate::terms;

#[must_use]
pub fn sacrifice(what: impl Into<terms::Sacrificed>) -> logic::CostOrEffect {
    let what = what.into();
    match &what {
        terms::Sacrificed::These(subject) if subject.is_this() => {
            let mut action =
                logic::CostOrEffect::new(logic::Effect::from(what), logic::CostExpr::default());
            action.self_cost = Some(terms::SelfCost::Sacrifice);
            action
        }
        terms::Sacrificed::Chosen(selection) => {
            let cost = selection.fixed_count().map_or_else(logic::CostExpr::unpayable, |count| {
                logic::CostExpr {
                    mana: logic::Cost::default(),
                    parts: vec![terms::CastCostPart::Sacrifice {
                        count,
                        filter: selection.filter.clone(),
                    }],
                }
            });
            logic::CostOrEffect::new(logic::Effect::from(what), cost)
        }
        terms::Sacrificed::These(_) => {
            logic::CostOrEffect::new(logic::Effect::from(what), logic::CostExpr::unpayable())
        }
    }
}

use crate::logic;
use crate::terms;

#[must_use]
pub fn sacrifice(what: impl Into<terms::Sacrificed>) -> logic::CostOrEffect {
    let what = what.into();
    let cost = match &what {
        terms::Sacrificed::Chosen(selection) => {
            selection.fixed_count().map_or_else(logic::CostExpr::unpayable, |count| {
                logic::CostExpr {
                    mana: logic::Cost::default(),
                    parts: vec![terms::CastCostPart::Sacrifice {
                        count,
                        filter: selection.filter.clone(),
                    }],
                }
            })
        }
        terms::Sacrificed::These(_) => logic::CostExpr::unpayable(),
    };
    logic::CostOrEffect::new(logic::Effect::from(what), cost)
}

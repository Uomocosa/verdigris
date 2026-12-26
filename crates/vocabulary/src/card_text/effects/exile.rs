use crate::logic;
use crate::terms;

#[must_use]
pub fn exile(subject: impl Into<terms::Exiled>) -> logic::CostOrEffect {
    let exiled: terms::Exiled = subject.into();
    let effect = logic::Effect::from(exiled.clone());
    let cost = match &exiled {
        terms::Exiled::These(_) => logic::CostExpr::unpayable(),
        terms::Exiled::Chosen(selection) => exile_cost(selection),
    };
    logic::CostOrEffect::new(effect, cost)
}

fn exile_cost(selection: &terms::Selection) -> logic::CostExpr {
    let Some(count) = selection.fixed_count() else {
        return logic::CostExpr::unpayable();
    };
    if selection.fixed_minimum() != Some(count) {
        return logic::CostExpr::unpayable();
    }
    let Some((from, filter)) = zone_and_rest(&selection.filter) else {
        return logic::CostExpr::unpayable();
    };
    logic::CostExpr {
        mana: logic::Cost::default(),
        parts: vec![terms::CastCostPart::Exile {
            count,
            from,
            filter: logic::Filter::from_condition(filter),
        }],
    }
}

fn zone_and_rest(filter: &logic::Filter) -> Option<(terms::ZoneName, logic::Condition)> {
    fn zone_of(condition: &logic::Condition) -> Option<terms::ZoneName> {
        match condition {
            logic::Condition::InZone(zone, role) if *role == terms::arg_ref::YOU => Some(*zone),
            logic::Condition::InZoneOf(zone, players) if *players == logic::Players::You => {
                Some(*zone)
            }
            _ => None,
        }
    }
    match &**filter {
        logic::Condition::All(children) => {
            let position = children.iter().position(|child| zone_of(child).is_some())?;
            let from = zone_of(children.get(position)?)?;
            let mut rest = children.clone();
            rest.remove(position);
            let filter = match rest.len() {
                0 => logic::Condition::True,
                1 => rest.into_iter().next()?,
                _ => logic::Condition::All(rest),
            };
            Some((from, filter))
        }
        single => Some((zone_of(single)?, logic::Condition::True)),
    }
}

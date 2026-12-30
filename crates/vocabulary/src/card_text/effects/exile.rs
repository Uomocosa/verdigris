use crate::YOU;
use crate::logic;
use crate::terms;

#[must_use]
pub fn exile(subject: impl Into<terms::Exiled>) -> logic::CostOrEffect {
    let exiled: terms::Exiled = subject.into();
    let effect = logic::Effect::from(exiled.clone());
    match &exiled {
        terms::Exiled::These(subject) if subject.is_this() => {
            logic::CostOrEffect::new(effect, logic::Cost::from(terms::SelfCost::Exile))
        }
        terms::Exiled::These(_) => logic::CostOrEffect::effect_only(effect),
        terms::Exiled::Chosen(selection) => match exile_cost(selection) {
            Some(cost) => logic::CostOrEffect::new(effect, cost),
            None => logic::CostOrEffect::effect_only(effect),
        },
        terms::Exiled::Materials(materials) => {
            logic::CostOrEffect::new(effect, logic::Cost::from(materials.clone()))
        }
    }
}

fn exile_cost(selection: &terms::Selection) -> Option<logic::Cost> {
    let count = selection.fixed_count()?;
    if selection.fixed_minimum() != Some(count) {
        return None;
    }
    let (from, filter) = zone_and_rest(&selection.filter)?;
    Some(logic::Cost {
        mana: logic::Mana::default(),
        parts: vec![terms::CostPart::Exile {
            count,
            from,
            filter: logic::Filter::from_condition(filter),
        }],
    })
}

fn zone_and_rest(filter: &logic::Filter) -> Option<(terms::ZoneName, logic::Condition)> {
    fn zone_of(condition: &logic::Condition) -> Option<terms::ZoneName> {
        match condition {
            logic::Condition::InZone(zone, role) if *role == terms::ArgRef::from(YOU) => {
                Some(*zone)
            }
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

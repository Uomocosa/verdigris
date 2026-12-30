use crate::logic;
use crate::logic::event_args::EventArgs;

pub fn bind<E: EventArgs>(condition: &logic::Condition, event: &E) -> logic::Condition {
    match condition {
        logic::Condition::ArgAmount(id, comparison) | logic::Condition::Count(id, comparison) => {
            let holds = event
                .arg(*id)
                .and_then(|value| match value {
                    logic::ArgValue::Amount(found) => Some(found),
                    logic::ArgValue::Entities(found) => found.len().try_into().ok(),
                    _ => None,
                })
                .is_some_and(|value| {
                    i32::try_from(value).is_ok_and(|narrow| comparison.holds(narrow))
                });
            if holds {
                logic::Condition::True
            } else {
                !logic::Condition::True
            }
        }
        logic::Condition::Of(role, inner) => {
            logic::Condition::Of(*role, Box::new(bind(inner, event)))
        }
        logic::Condition::Each(set, inner) => {
            logic::Condition::Each(*set, Box::new(bind(inner, event)))
        }
        logic::Condition::AnyPlayer(set, inner) => {
            logic::Condition::AnyPlayer(*set, Box::new(bind(inner, event)))
        }
        logic::Condition::All(conditions) => {
            logic::Condition::All(conditions.iter().map(|inner| bind(inner, event)).collect())
        }
        logic::Condition::Any(conditions) => {
            logic::Condition::Any(conditions.iter().map(|inner| bind(inner, event)).collect())
        }
        logic::Condition::Not(inner) => logic::Condition::Not(Box::new(bind(inner, event))),
        logic::Condition::EachAssigned(filter, definition) => logic::Condition::EachAssigned(
            Box::new(logic::Filter::from_condition(filter.bind(event))),
            definition.clone(),
        ),
        _ => condition.clone(),
    }
}

#[cfg(test)]
mod tests {
    use crate::ATTACK;
    use crate::card_text;
    use crate::events;
    use crate::logic;
    use crate::terms;

    use super::bind;

    use bevy::prelude::Entity;

    #[test]
    fn test_usage() {
        let draw_two = events::Draw {
            drawn: Vec::new(),
            player: terms::PlayerId(Entity::PLACEHOLDER),
            amount: 2,
            cause: terms::EventId("608.2/resolve"),
        };
        let at_least_two = events::Draw::AMOUNT.is_amount(terms::Value(2).or_more());
        assert_eq!(bind(&at_least_two, &draw_two), logic::Condition::True);
        let assigned = logic::Condition::EachAssigned(
            Box::new(card_text::attacking()),
            ATTACK.named().unwrap(),
        );
        assert_eq!(bind(&assigned, &draw_two), assigned);
    }

    #[test]
    fn bind_rewrites_event_field_against_the_event_amount() {
        let draw_two = events::Draw {
            drawn: Vec::new(),
            player: terms::PlayerId(Entity::PLACEHOLDER),
            amount: 2,
            cause: terms::EventId("608.2/resolve"),
        };
        let at_least_three = events::Draw::AMOUNT.is_amount(terms::Value(3).or_more());
        assert_eq!(bind(&at_least_three, &draw_two), !logic::Condition::True);
        let nested = logic::Condition::All(vec![
            events::Draw::AMOUNT.is_amount(terms::Value(2).or_more()),
            logic::Condition::True,
        ]);
        assert_eq!(
            bind(&nested, &draw_two),
            logic::Condition::All(vec![logic::Condition::True, logic::Condition::True])
        );
        let missing = events::Draw::AMOUNT.is_amount(terms::Value(1).or_more());
        assert_eq!(
            bind(
                &missing,
                &events::WinGame {
                    player: terms::PlayerId(Entity::PLACEHOLDER)
                },
            ),
            !logic::Condition::True
        );
    }
}

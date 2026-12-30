use crate::logic;
use crate::terms;

pub fn costs_more(
    all: &logic::ObjectsGroup,
    amount: impl Into<terms::CostAmount>,
) -> terms::CostChange {
    terms::CostChange {
        filter: (**all).clone(),
        change: terms::Change::CostIncrease {
            amount: amount.into(),
        },
    }
}

#[cfg(test)]
mod tests {
    use crate::CREATURE;
    use crate::card_text;
    use crate::cost;
    use crate::events;
    use crate::terms;

    use super::costs_more;

    #[test]
    fn test_usage() {
        let cast_only =
            costs_more(&card_text::all(card_text::spell() & CREATURE), cost![1]).to(terms::cast());
        assert_eq!(cast_only.filter, card_text::spell() & CREATURE);
        let terms::Modification::Rule(cast_rule) = &cast_only.modification else {
            panic!("costs_more names a rule change");
        };
        assert_eq!(
            *cast_rule,
            terms::RuleChange {
                target: terms::Target::CostPattern(terms::CostPattern {
                    events: terms::CostEvents::Cast,
                    from: None,
                }),
                change: terms::Change::CostIncrease {
                    amount: terms::CostAmount::from(cost![1]),
                },
            }
        );
        assert!(cast_rule.target.covers(&terms::Target::event::<events::Cast>()));
        assert!(!cast_rule.target.covers(&terms::Target::event::<events::Attack>()));
        let both = costs_more(&card_text::all(card_text::spell() & CREATURE), cost![1])
            .to(terms::cast() | terms::activate());
        let terms::Modification::Rule(both_rule) = &both.modification else {
            panic!("costs_more names a rule change");
        };
        assert_eq!(
            *both_rule,
            terms::RuleChange {
                target: terms::Target::CostPattern(terms::CostPattern {
                    events: terms::CostEvents::CastAndActivate,
                    from: None,
                }),
                change: terms::Change::CostIncrease {
                    amount: terms::CostAmount::from(cost![1]),
                },
            }
        );
        assert!(both_rule.target.covers(&terms::Target::event::<events::Cast>()));
        assert!(both_rule.target.covers(&terms::Target::event::<events::Activate>()));
        assert!(!both_rule.target.covers(&terms::Target::event::<events::Attack>()));
        assert_eq!(both.filter, card_text::spell() & CREATURE);
    }
}

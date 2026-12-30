use crate::logic;
use crate::terms;

pub fn costs_less(
    all: &logic::ObjectsGroup,
    amount: impl Into<terms::CostAmount>,
) -> terms::CostChange {
    terms::CostChange {
        filter: (**all).clone(),
        change: terms::Change::CostReduction {
            amount: amount.into(),
        },
    }
}

#[cfg(test)]
mod tests {
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::card_text;
    use crate::cost;
    use crate::terms;

    use super::costs_less;

    #[test]
    fn test_usage() {
        let plainly =
            costs_less(&card_text::all(card_text::spell()), cost![1]).to(terms::activate());
        let terms::Modification::Rule(plain_rule) = &plainly.modification else {
            panic!("costs_less names a rule change");
        };
        assert_eq!(
            *plain_rule,
            terms::RuleChange {
                target: terms::Target::CostPattern(terms::CostPattern {
                    events: terms::CostEvents::Activate,
                    from: None,
                }),
                change: terms::Change::CostReduction {
                    amount: terms::CostAmount::from(cost![1]),
                },
            }
        );
        let counted = costs_less(
            &card_text::all(card_text::spell()),
            cost![1] * terms::Count::Matching(card_text::artifact()),
        )
        .to(terms::cast());
        let terms::Modification::Rule(counted_rule) = &counted.modification else {
            panic!("costs_less names a rule change");
        };
        assert_eq!(
            counted_rule.target,
            terms::Target::CostPattern(terms::cast())
        );
        assert_eq!(
            counted_rule.change,
            terms::Change::CostReduction {
                amount: terms::CostAmount {
                    mana: cost![1],
                    per: Some(terms::Count::Matching(card_text::artifact())),
                    paid_with: None,
                },
            }
        );
        let from_graveyard = costs_less(&card_text::all(card_text::spell()), cost![1])
            .to(terms::cast().from(GRAVEYARD));
        let terms::Modification::Rule(graveyard_rule) = &from_graveyard.modification else {
            panic!("costs_less names a rule change");
        };
        assert_eq!(
            graveyard_rule.target,
            terms::Target::CostPattern(terms::CostPattern {
                events: terms::CostEvents::Cast,
                from: Some(terms::OriginZone::In(terms::ZoneName::Graveyard)),
            })
        );
        let not_from_hand =
            costs_less(&card_text::all(card_text::spell()), cost![1]).to(terms::cast().from(!HAND));
        let terms::Modification::Rule(hand_rule) = &not_from_hand.modification else {
            panic!("costs_less names a rule change");
        };
        assert_eq!(
            hand_rule.target,
            terms::Target::CostPattern(terms::CostPattern {
                events: terms::CostEvents::Cast,
                from: Some(terms::OriginZone::NotIn(terms::ZoneName::Hand)),
            })
        );
    }
}

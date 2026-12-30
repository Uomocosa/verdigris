use crate::terms;

pub fn stamp_paid_instance(
    ability: &mut terms::ActivatedAbility,
    id: terms::KeywordId,
    instance: u32,
) {
    match ability {
        terms::ActivatedAbility::Effect {
            effect,
            instructions,
            keyword,
            ..
        } => {
            *keyword = Some(id);
            effect.stamp_paid_instance(id, instance);
            if let Some(condition) = &mut instructions.only_if {
                condition.stamp_paid_instance(id, instance);
            }
        }
        terms::ActivatedAbility::Mana { .. } => {}
    }
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    use super::stamp_paid_instance;

    #[test]
    fn test_usage() {
        let id = terms::KeywordId("702.157a/squad");
        let amount = terms::Amount::PaidAdditionalCost {
            id,
            instance: 0,
            of: THIS.into(),
        };
        let mut ability = terms::ActivatedAbility::Effect {
            cost: logic::Mana::default().into(),
            effect: Box::new(card_text::draw(amount)),
            zone: terms::ZoneName::Battlefield,
            timing: terms::Timing::Instant,
            instructions: terms::ActivationInstructions {
                only_if: Some(logic::Condition::PaidAdditionalCost(id, 0)),
                limit: terms::ActivationLimit::Unlimited,
            },
            keyword: None,
        };
        stamp_paid_instance(&mut ability, id, 1);
        let terms::ActivatedAbility::Effect {
            effect,
            instructions,
            keyword,
            ..
        } = &ability
        else {
            panic!("the ability stays an effect ability");
        };
        assert_eq!(
            *keyword,
            Some(id),
            "the stamping keyword is the ability's keyword"
        );
        assert_eq!(
            effect.as_ref(),
            &card_text::draw(terms::Amount::PaidAdditionalCost {
                id,
                instance: 1,
                of: THIS.into(),
            })
        );
        assert_eq!(
            instructions.only_if,
            Some(logic::Condition::PaidAdditionalCost(id, 1))
        );
    }
}

use crate::terms;

pub fn stamp_paid_instance(
    ability: &mut terms::TriggeredAbility,
    id: terms::KeywordId,
    instance: u32,
) {
    ability.keyword = Some(id);
    if let Some(condition) = &mut ability.intervening_if {
        condition.stamp_paid_instance(id, instance);
    }
    if let terms::TriggerEvent::Provided { subject, .. } = &mut ability.event {
        subject.stamp_paid_instance(id, instance);
    }
    ability.effect.stamp_paid_instance(id, instance);
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::card_text;
    use crate::terms;

    use super::stamp_paid_instance;

    #[test]
    fn test_usage() {
        let id = terms::KeywordId("702.157a/squad");
        let mut ability = terms::TriggeredAbility {
            pair: None,
            keyword: None,
            event: terms::TriggerEvent::Immediately,
            intervening_if: None,
            effect: card_text::draw(terms::Amount::PaidAdditionalCost {
                id,
                instance: 0,
                of: THIS.into(),
            }),
            functions_in: None,
        };
        stamp_paid_instance(&mut ability, id, 1);
        assert_eq!(
            ability.keyword,
            Some(id),
            "the stamping keyword is the ability's keyword"
        );
        assert_eq!(
            ability.effect.kind,
            terms::EffectKind::Draw(terms::Amount::PaidAdditionalCost {
                id,
                instance: 1,
                of: THIS.into(),
            })
        );
    }
}

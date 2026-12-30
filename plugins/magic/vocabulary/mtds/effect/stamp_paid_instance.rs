use crate::logic;
use crate::terms;

pub fn stamp_paid_instance(effect: &mut logic::Effect, id: terms::KeywordId, instance: u32) {
    effect.kind.stamp_paid_instance(id, instance);
    for kind in effect.follow_ups.iter_mut().flatten() {
        kind.stamp_paid_instance(id, instance);
    }
    if let Some(then) = &mut effect.then {
        then.stamp_paid_instance(id, instance);
    }
    if let Some(target) = &mut effect.target {
        target.stamp_paid_instance(id, instance);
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
        let mut effect = logic::Effect::from_kind(terms::EffectKind::Draw(amount));
        stamp_paid_instance(&mut effect, id, 1);
        assert_eq!(
            effect,
            card_text::draw(terms::Amount::PaidAdditionalCost {
                id,
                instance: 1,
                of: THIS.into(),
            })
        );
    }
}

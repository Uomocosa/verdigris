use crate::logic;
use crate::terms;

pub fn split_at_may(effect: &logic::Effect) -> Option<(logic::Effect, logic::Effect)> {
    let nothing = || logic::Effect::from_kind(terms::EffectKind::Nothing);
    let may_or_else_pay = matches!(
        &effect.kind,
        terms::EffectKind::MayOrElse { then, .. } if matches!(then.kind, terms::EffectKind::Pay(_))
    );
    let bare_pay = effect.may.is_some() && matches!(effect.kind, terms::EffectKind::Pay(_));
    if effect.then.is_some() && !may_or_else_pay && !bare_pay {
        return None;
    }
    if bare_pay {
        return Some((nothing(), effect.clone().otherwise(nothing())));
    }
    if matches!(effect.kind, terms::EffectKind::MayOrElse { .. })
        && effect.follow_ups.iter().all(Option::is_none)
    {
        return Some((
            logic::Effect::from_kind(terms::EffectKind::Nothing),
            effect.clone(),
        ));
    }
    let index = effect.follow_ups.iter().rposition(|follow_up| {
        matches!(follow_up, Some(kind) if matches!(kind, terms::EffectKind::MayOrElse { .. })
            || (effect.may.is_some() && matches!(kind, terms::EffectKind::Pay(_))))
    })?;
    if effect.follow_ups.iter().skip(index.saturating_add(1)).any(Option::is_some) {
        return None;
    }
    let kind = effect.follow_ups.get(index)?.clone()?;
    let mut before = effect.to_owned();
    if let Some(slot) = before.follow_ups.get_mut(index) {
        *slot = None;
    }
    let mut may = logic::Effect::from_kind(kind);
    may.may = effect.may;
    let may = if matches!(may.kind, terms::EffectKind::MayOrElse { .. }) {
        may
    } else {
        may.otherwise(nothing())
    };
    Some((before, may))
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::cost;
    use crate::terms;

    use crate::POISON;
    use crate::THIS;
    use crate::YOU;

    use super::split_at_may;

    #[test]
    fn test_usage() {
        let effect = card_text::put_counters(1 * POISON).on(THIS)
            & YOU.may(card_text::draw(1)).otherwise(card_text::gain_life(1));
        let (before, may) = split_at_may(&effect).expect("a trailing may-or-else splits");
        assert!(matches!(before.kind, terms::EffectKind::PutCounters { .. }));
        assert_eq!(before.follow_ups, [None, None, None, None]);
        assert!(matches!(may.kind, terms::EffectKind::MayOrElse { .. }));
        assert_eq!(
            may.may,
            Some(terms::Subject::One(terms::ArgRef::from(crate::YOU)))
        );
        assert!(split_at_may(&card_text::draw(1)).is_none());
        let first = YOU.may(card_text::draw(1)) & card_text::gain_life(1);
        assert!(split_at_may(&first).is_none(), "nothing follows the may");
        let bare = YOU.may(card_text::draw(1)).otherwise(card_text::gain_life(1));
        let (before, may) = split_at_may(&bare).expect("a bare may-or-else splits");
        assert!(matches!(before.kind, terms::EffectKind::Nothing));
        assert!(matches!(may.kind, terms::EffectKind::MayOrElse { .. }));
        assert_eq!(
            may.may,
            Some(terms::Subject::One(terms::ArgRef::from(crate::YOU)))
        );
        let paying = YOU
            .may(card_text::pay(cost![1]).then(|_| card_text::lose_life(1)))
            .otherwise(card_text::gain_life(1));
        assert!(
            split_at_may(&paying).is_some(),
            "a bare pay may-or-else with a `then` splits, so its payment can be held"
        );
        let choosing = YOU
            .may(card_text::draw(1).then(|_| card_text::lose_life(1)))
            .otherwise(card_text::gain_life(1));
        assert!(
            split_at_may(&choosing).is_none(),
            "a bare non-pay may-or-else with a `then` does not split"
        );
        let bare_paying = YOU.may(card_text::pay(cost![1]).then(|_| card_text::lose_life(1)));
        let (before, may) =
            split_at_may(&bare_paying).expect("a bare may that pays splits like a may-or-else");
        assert!(matches!(before.kind, terms::EffectKind::Nothing));
        let terms::EffectKind::MayOrElse { then, otherwise } = &may.kind else {
            panic!("a bare may that pays is held as a may-or-else");
        };
        assert!(matches!(then.kind, terms::EffectKind::Pay(_)));
        assert!(matches!(otherwise.kind, terms::EffectKind::Nothing));
        assert_eq!(
            may.may,
            Some(terms::Subject::One(terms::ArgRef::from(crate::YOU)))
        );
        assert!(
            split_at_may(&YOU.may(card_text::draw(1))).is_none(),
            "a bare may that does not pay is asked without a split"
        );
        let trailing_pay = card_text::draw(1) & YOU.may(card_text::pay(cost![1]));
        let (before, may) =
            split_at_may(&trailing_pay).expect("a trailing bare may that pays splits");
        assert!(matches!(before.kind, terms::EffectKind::Draw(_)));
        assert!(matches!(may.kind, terms::EffectKind::MayOrElse { .. }));
    }
}

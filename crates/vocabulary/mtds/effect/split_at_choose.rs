use crate::logic;
use crate::terms;

pub fn split_at_choose(effect: &logic::Effect) -> Option<(logic::Effect, logic::Effect)> {
    let chain: Vec<Option<terms::EffectKind>> = std::iter::once(Some(effect.kind.clone()))
        .chain(effect.follow_ups.iter().cloned())
        .collect();
    let choose = chain.iter().position(|kind| {
        matches!(
            kind,
            Some(
                terms::EffectKind::Choose { .. }
                    | terms::EffectKind::Search { .. }
                    | terms::EffectKind::LookAtTop { .. }
                    | terms::EffectKind::ExileFromTop { .. }
            )
        )
    })?;
    let following: Vec<terms::EffectKind> =
        chain.iter().skip(choose.saturating_add(1)).flatten().cloned().collect();
    if following.is_empty() {
        return None;
    }
    let mut before = effect.clone();
    before.follow_ups = [None, None, None, None];
    for (slot, source) in before.follow_ups.iter_mut().zip(effect.follow_ups.iter()).take(choose) {
        slot.clone_from(source);
    }
    let mut rest = effect.clone();
    rest.kind = following.first()?.clone();
    rest.follow_ups = [
        following.get(1).cloned(),
        following.get(2).cloned(),
        following.get(3).cloned(),
        None,
    ];
    rest.then = None;
    rest.may = None;
    Some((before, rest))
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::card_text;
    use crate::terms;
    use crate::terms::arg_ref::OWNER;

    use super::split_at_choose;

    #[test]
    fn test_usage() {
        let effect = card_text::choose(1, card_text::permanent())
            .then(|chosen| card_text::put(chosen.object()).into(HAND.of(OWNER)))
            & card_text::draw(1);
        let (before, rest) =
            split_at_choose(&effect).expect("a choose with a following instruction splits");
        assert!(matches!(before.kind, terms::EffectKind::Choose { .. }));
        assert_eq!(before.follow_ups, [None, None, None, None]);
        assert!(before.then.is_some());
        assert!(matches!(rest.kind, terms::EffectKind::Draw(_)));
        assert_eq!(rest.follow_ups, [None, None, None, None]);
        assert!(rest.then.is_none());
        let chained = card_text::gain_life(1)
            & card_text::choose(1, card_text::permanent()).into()
            & card_text::draw(1)
            & card_text::lose_life(2);
        let (before, rest) = split_at_choose(&chained).expect("a chained choose splits");
        assert!(matches!(before.kind, terms::EffectKind::GainLife(_)));
        assert!(matches!(
            before.follow_ups[0],
            Some(terms::EffectKind::Choose { .. })
        ));
        assert_eq!(before.follow_ups[1..], [None, None, None]);
        assert!(matches!(rest.kind, terms::EffectKind::Draw(_)));
        assert!(matches!(
            rest.follow_ups[0],
            Some(terms::EffectKind::LoseLife(_))
        ));
        assert!(split_at_choose(&card_text::choose(1, card_text::permanent())).is_none());
        assert!(split_at_choose(&card_text::draw(1)).is_none());
    }
}

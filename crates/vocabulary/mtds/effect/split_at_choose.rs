use crate::logic;
use crate::terms;

pub fn split_at_choose(effect: &logic::Effect) -> Option<(logic::Effect, logic::Effect)> {
    const fn is_choice(kind: &terms::EffectKind) -> bool {
        matches!(kind, terms::EffectKind::Choose { .. }) || is_held(kind)
    }
    const fn is_held(kind: &terms::EffectKind) -> bool {
        matches!(
            kind,
            terms::EffectKind::Search { .. }
                | terms::EffectKind::LookAtTop { .. }
                | terms::EffectKind::ExileFromTop { .. }
                | terms::EffectKind::RevealTop { .. }
        )
    }
    fn split_in_then(effect: &logic::Effect) -> Option<(logic::Effect, logic::Effect)> {
        let next = effect.then.as_deref()?;
        if is_held(&next.kind) {
            let following: Vec<terms::EffectKind> =
                next.follow_ups.iter().flatten().cloned().collect();
            if !following.is_empty() {
                let mut before_next = next.clone();
                before_next.follow_ups = [None, None, None, None];
                let rest = rest_from(next, &following)?;
                let mut before = effect.clone();
                before.then = Some(Box::new(before_next));
                return Some((before, rest));
            }
            let rest = next.then.clone()?;
            let mut before_next = next.clone();
            before_next.then = None;
            let mut before = effect.clone();
            before.then = Some(Box::new(before_next));
            return Some((before, *rest));
        }
        let (before_next, rest) = split_in_then(next)?;
        let mut before = effect.clone();
        before.then = Some(Box::new(before_next));
        Some((before, rest))
    }
    fn copied_up_to(effect: &logic::Effect, upto: usize) -> logic::Effect {
        let mut before = effect.clone();
        before.follow_ups = [None, None, None, None];
        for (slot, source) in before.follow_ups.iter_mut().zip(effect.follow_ups.iter()).take(upto)
        {
            slot.clone_from(source);
        }
        before
    }
    fn rest_from(base: &logic::Effect, following: &[terms::EffectKind]) -> Option<logic::Effect> {
        let mut rest = base.clone();
        rest.kind = following.first()?.clone();
        rest.follow_ups = [
            following.get(1).cloned(),
            following.get(2).cloned(),
            following.get(3).cloned(),
            None,
        ];
        Some(rest)
    }

    let chain: Vec<Option<terms::EffectKind>> = std::iter::once(Some(effect.kind.clone()))
        .chain(effect.follow_ups.iter().cloned())
        .collect();
    let choose = chain.iter().position(|kind| kind.as_ref().is_some_and(is_choice));
    let Some(choose) = choose else {
        return split_in_then(effect);
    };
    let following: Vec<terms::EffectKind> =
        chain.iter().skip(choose.saturating_add(1)).flatten().cloned().collect();
    if following.is_empty() {
        let is_choose = matches!(
            chain.get(choose),
            Some(Some(terms::EffectKind::Choose { .. }))
        );
        if is_choose
            && let Some(first) = effect.then.as_deref()
            && let Some(rest) = first.then.clone()
        {
            let mut before = copied_up_to(effect, choose);
            let mut first = first.clone();
            first.then = None;
            before.then = Some(Box::new(first));
            return Some((before, *rest));
        }
        let held = chain.get(choose).and_then(Option::as_ref).is_some_and(is_held);
        if held && effect.then.is_some() {
            let mut before = copied_up_to(effect, choose);
            let rest = effect.then.clone()?;
            before.then = None;
            return Some((before, *rest));
        }
        return split_in_then(effect);
    }
    let before = copied_up_to(effect, choose);
    let mut rest = rest_from(effect, &following)?;
    rest.then = None;
    rest.may = None;
    Some((before, rest))
}

#[cfg(test)]
mod tests {
    use crate::CREATURE;
    use crate::HAND;
    use crate::LIBRARY;
    use crate::YOU;
    use crate::card_text;
    use crate::logic;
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
        let chained: logic::Effect = card_text::gain_life(1)
            & logic::Effect::from(card_text::choose(1, card_text::permanent()))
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
        let revealed = card_text::reveal_top(2, LIBRARY.of(YOU))
            .matching(card_text::card_type(CREATURE))
            .then(|revealed| card_text::put(revealed.not_cast()).on_bottom_of(LIBRARY.of(YOU)))
            .then(|_| card_text::gain_life(3));
        let (before, rest) =
            split_at_choose(&revealed).expect("a second follow-up after a reveal splits");
        assert!(
            matches!(
                before.kind,
                terms::EffectKind::RevealTop { then: Some(_), .. }
            ),
            "the put on the bottom stays with the reveal"
        );
        assert!(matches!(rest.kind, terms::EffectKind::GainLife(_)));
        let looked = card_text::look_at_top(1, LIBRARY.of(YOU))
            .then(|_| card_text::gain_life(1))
            .then(|_| card_text::gain_life(3));
        let (before, rest) =
            split_at_choose(&looked).expect("a second follow-up after a look splits");
        assert!(matches!(
            before.kind,
            terms::EffectKind::LookAtTop { then: Some(_), .. }
        ));
        assert!(matches!(rest.kind, terms::EffectKind::GainLife(_)));
        let exiled = card_text::exile_from_top_of(LIBRARY.of(YOU))
            .until(card_text::creature())
            .then(|_| card_text::gain_life(1))
            .then(|_| card_text::gain_life(3));
        let (before, rest) =
            split_at_choose(&exiled).expect("a second follow-up after an exile splits");
        assert!(matches!(
            before.kind,
            terms::EffectKind::ExileFromTop { then: Some(_), .. }
        ));
        assert!(matches!(rest.kind, terms::EffectKind::GainLife(_)));
        let searched_then_then = YOU
            .search(LIBRARY.of(YOU))
            .for_(card_text::one(card_text::permanent()))
            .then(|_| card_text::gain_life(1))
            .then(|_| card_text::gain_life(3));
        let (before, rest) =
            split_at_choose(&searched_then_then).expect("a second follow-up after a search splits");
        assert!(matches!(
            before.kind,
            terms::EffectKind::Search { then: Some(_), .. }
        ));
        assert!(matches!(rest.kind, terms::EffectKind::GainLife(_)));
        let searched = card_text::gain_life(1)
            & YOU
                .search(LIBRARY.of(YOU))
                .for_(card_text::one(card_text::permanent()))
                .then(|found| card_text::put(found.objects()).into(HAND.of(OWNER)))
            & YOU.shuffle();
        let (before, rest) = split_at_choose(&searched).expect("a search in a `then` chain splits");
        assert!(matches!(before.kind, terms::EffectKind::GainLife(_)));
        assert!(matches!(
            before.then.as_deref().map(|effect| &effect.kind),
            Some(terms::EffectKind::Search { .. })
        ));
        assert!(matches!(rest.kind, terms::EffectKind::Shuffle { .. }));
        let chosen_then_put = card_text::choose(1, card_text::permanent())
            .then(|chosen| card_text::put(chosen.object()).into(HAND.of(OWNER)))
            & YOU.draw(1);
        let (before, rest) =
            split_at_choose(&chosen_then_put).expect("the draw after the put splits");
        assert!(matches!(before.kind, terms::EffectKind::Choose { .. }));
        assert!(matches!(
            before.then.as_deref().map(|effect| &effect.kind),
            Some(terms::EffectKind::PutIntoZone { .. })
        ));
        assert!(matches!(rest.kind, terms::EffectKind::Draw(_)));
    }
}

use crate::logic;

pub fn split_first(effect: &logic::Effect) -> (logic::Effect, Option<logic::Effect>) {
    let Some(second) = effect.follow_ups.first().cloned().flatten() else {
        return (effect.clone(), None);
    };
    let rest = logic::Effect {
        kind: second,
        follow_ups: [
            effect.follow_ups.get(1).cloned().flatten(),
            effect.follow_ups.get(2).cloned().flatten(),
            effect.follow_ups.get(3).cloned().flatten(),
            None,
        ],
        then: effect.then.clone(),
        target: None,
        affected: None,
        duration: effect.duration,
        may: None,
        object: None,
    };
    let mut first = effect.clone();
    first.follow_ups = [None, None, None, None];
    first.then = None;
    (first, Some(rest))
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::terms;

    use super::split_first;

    #[test]
    fn test_usage() {
        let joined = card_text::draw(1) & card_text::lose_life(1) & card_text::gain_life(1);
        let (first, rest) = split_first(&joined);
        assert_eq!(first.kind, terms::EffectKind::Draw(terms::Amount::Fixed(1)));
        assert_eq!(first.follow_ups, [None, None, None, None]);
        let rest = rest.expect("the second instruction is the rest");
        assert_eq!(
            rest.kind,
            terms::EffectKind::LoseLife(terms::Amount::Fixed(1))
        );
        assert_eq!(
            rest.follow_ups[0],
            Some(terms::EffectKind::GainLife(terms::Amount::Fixed(1)))
        );
        let single = card_text::draw(1);
        let (only, rest) = split_first(&single);
        assert_eq!(only, single);
        assert!(rest.is_none());
    }
}

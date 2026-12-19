use crate::terms;

pub fn split_may(mut then: terms::Then) -> Option<(terms::Then, terms::Then)> {
    let terms::Then::Effects(effects) = &mut then;
    if effects.is_empty()
        || !effects.iter().any(|effect| effect.may.is_some())
        || effects.iter().any(|effect| matches!(effect.kind, terms::EffectKind::MayOrElse { .. }))
    {
        return None;
    }
    let mut accepted = Vec::new();
    let mut mandatory = Vec::new();
    for mut effect in effects.drain(..) {
        if effect.may.is_some() {
            effect.may = None;
        } else {
            mandatory.push(effect.clone());
        }
        accepted.push(effect);
    }
    Some((
        terms::Then::Effects(accepted),
        terms::Then::Effects(mandatory),
    ))
}

#[cfg(test)]
mod tests {
    use super::split_may;
    use crate::card_text;
    use crate::terms;

    #[test]
    fn test_usage() {
        let mut mixed = card_text::may(card_text::draw(1));
        let terms::Then::Effects(effects) = &mut mixed;
        effects.push(card_text::lose_life(1));
        let (accepted, mandatory) = split_may(mixed).expect("a mixed Then splits");
        let terms::Then::Effects(accepted) = &accepted;
        assert_eq!(accepted.len(), 2);
        assert!(accepted.iter().all(|effect| effect.may.is_none()));
        let terms::Then::Effects(mandatory) = &mandatory;
        assert_eq!(mandatory.len(), 1);
        assert!(matches!(
            mandatory[0].kind,
            terms::EffectKind::LoseLife(terms::Amount::Fixed(1))
        ));
        let all_may = card_text::may(vec![card_text::mill(5), card_text::draw(1)]);
        let (_, mandatory) = split_may(all_may).expect("an all-may Then splits");
        assert_eq!(mandatory, terms::Then::Effects(Vec::new()));
        let plain = terms::Then::Effects(vec![card_text::draw(1)]);
        assert_eq!(split_may(plain), None);
    }
}

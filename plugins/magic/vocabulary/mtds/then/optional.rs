use crate::terms;

pub fn optional(mut then: terms::Then) -> Option<terms::Then> {
    let terms::Then::Effects(effects) = &mut then;
    if effects.is_empty()
        || effects.iter().any(|effect| {
            effect.may.is_none() || matches!(effect.kind, terms::EffectKind::MayOrElse { .. })
        })
    {
        return None;
    }
    for effect in effects.iter_mut() {
        effect.may = None;
    }
    Some(then)
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    use super::optional;

    #[test]
    fn test_usage() {
        let pair = card_text::may(vec![card_text::mill(5), card_text::draw(1)]);
        let stripped = optional(pair).expect("every effect is a may effect");
        let terms::Then::Effects(effects) = &stripped;
        assert_eq!(effects.len(), 2);
        assert!(effects.iter().all(|effect| effect.may.is_none()));
        assert_eq!(
            effects[0].kind,
            logic::Effect::from_kind(terms::EffectKind::Mill(terms::Amount::Fixed(5))).kind
        );
        let mandatory = terms::Then::from(card_text::draw(1));
        assert_eq!(optional(mandatory), None);
    }
}

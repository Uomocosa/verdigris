use crate::logic;

pub fn then<R: Into<logic::Effect>>(
    effect: logic::Effect,
    follow_up: impl FnOnce(logic::Created) -> R,
) -> logic::Effect {
    logic::Effect {
        then: Some(Box::new(follow_up(logic::Created).into())),
        ..effect
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::terms;

    use super::then;

    #[test]
    fn test_usage() {
        let chained = then(card_text::draw(1), |_| card_text::draw(2));
        assert_eq!(
            chained.then.map(|effect| effect.kind),
            Some(terms::EffectKind::Draw(terms::Amount::Fixed(2)))
        );
    }
}

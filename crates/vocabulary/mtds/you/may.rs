use crate::logic;

pub fn may(_: logic::You, effect: logic::Effect) -> logic::Effect {
    logic::Effect {
        may: Some(logic::You.into()),
        ..effect
    }
}

#[cfg(test)]
mod tests {
    use crate::YOU;
    use crate::logic;
    use crate::terms;

    use super::may;

    #[test]
    fn test_usage() {
        let effect = may(
            logic::You,
            logic::Effect {
                kind: terms::EffectKind::Draw(terms::Amount::Fixed(1)),
                follow_ups: [None, None, None, None],
                then: None,
                target: None,
                affected: None,
                duration: terms::Duration::Instant,
                may: None,
                object: None,
            },
        );
        assert_eq!(effect.may, Some(terms::Subject::One(terms::arg_ref::YOU)));
        assert_eq!(
            effect.kind,
            terms::EffectKind::Draw(terms::Amount::Fixed(1))
        );
        assert_eq!(YOU.may(effect.clone()).may, effect.may);
    }
}

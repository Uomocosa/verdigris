use crate::logic;

pub fn to(effect: logic::Effect, target: impl Into<logic::Target>) -> logic::Effect {
    logic::Effect {
        target: Some(target.into()),
        ..effect
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    use crate::POISON;
    use crate::THIS;
    use crate::any_target;

    use super::to;

    #[test]
    fn test_usage() {
        let untargeted = logic::Effect {
            kind: terms::EffectKind::Damage(terms::Amount::Fixed(3)),
            follow_ups: [None, None, None, None],
            then: None,
            target: None,
            affected: None,
            duration: terms::Duration::Instant,
            may: None,
            object: None,
        };
        let effect = to(untargeted, card_text::target(1, any_target()));
        assert_eq!(
            effect.kind,
            terms::EffectKind::Damage(terms::Amount::Fixed(3))
        );
        assert_eq!(effect.target, Some(card_text::target(1, any_target())));
    }

    #[test]
    fn to_this_targets_the_sources_own_creature() {
        let effect = to(card_text::get(3 * POISON), THIS);
        let target = effect.target.unwrap();
        assert_eq!(target.count, 1);
        assert_eq!(target.filter, crate::creature() & logic::Filter::from(THIS));
    }
}

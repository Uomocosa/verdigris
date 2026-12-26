use crate::logic;
use crate::terms;

pub fn otherwise(effect: logic::Effect, otherwise: impl Into<logic::Effect>) -> logic::Effect {
    let otherwise = otherwise.into();
    if effect.may.is_none() && matches!(effect.kind, terms::EffectKind::Conditional { .. }) {
        let mut effect = effect;
        if let terms::EffectKind::Conditional {
            otherwise: branch, ..
        } = &mut effect.kind
        {
            **branch = otherwise.kind;
        }
        return effect;
    }
    let then = logic::Effect {
        may: None,
        ..effect.clone()
    };
    logic::Effect {
        kind: terms::EffectKind::MayOrElse {
            then: Box::new(then),
            otherwise: Box::new(otherwise),
        },
        follow_ups: [None, None, None, None],
        ..effect
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    use crate::YOU;

    #[test]
    fn test_usage() {
        let effect = YOU.may(card_text::draw(1)).otherwise(card_text::gain_life(1));
        assert_eq!(effect.may, Some(terms::Subject::One(terms::arg_ref::YOU)));
        let terms::EffectKind::MayOrElse { then, otherwise } = &effect.kind else {
            panic!("otherwise must build a may-or-else effect");
        };
        assert_eq!(then.kind, terms::EffectKind::Draw(terms::Amount::Fixed(1)));
        assert_eq!(
            otherwise.kind,
            terms::EffectKind::GainLife(terms::Amount::Fixed(1))
        );
        let conditional =
            card_text::draw(2).if_(logic::Condition::True).otherwise(card_text::draw(1));
        let terms::EffectKind::Conditional { otherwise, .. } = &conditional.kind else {
            panic!("otherwise after an if_ must set the conditional branch");
        };
        assert_eq!(
            **otherwise,
            terms::EffectKind::Draw(terms::Amount::Fixed(1))
        );
    }
}

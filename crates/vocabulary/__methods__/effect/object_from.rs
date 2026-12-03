use crate::logic;
use crate::terms;

pub fn object_from(effect: logic::Effect, object: impl Into<terms::ArgRef>) -> logic::Effect {
    logic::Effect {
        object: Some(object.into()),
        ..effect
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::terms;

    use super::object_from;

    #[test]
    fn test_usage() {
        let permanent = terms::ArgId("permanent");
        let effect = object_from(card_text::regeneration_applied(), permanent);
        assert_eq!(effect.object, Some(terms::ArgRef::Arg(permanent)));
        assert_eq!(effect.kind, terms::EffectKind::RegenerationApplied);
    }
}

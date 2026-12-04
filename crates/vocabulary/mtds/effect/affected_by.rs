use crate::logic;
use crate::terms;

pub fn affected_by(effect: logic::Effect, affected: impl Into<terms::Subject>) -> logic::Effect {
    logic::Effect {
        affected: Some(affected.into()),
        ..effect
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::terms;

    use super::affected_by;

    #[test]
    fn test_usage() {
        let hook_player = terms::arg_ref::HOOKED_PLAYER;
        let effect = affected_by(card_text::draw(1), hook_player);
        assert_eq!(effect.affected, Some(terms::Subject::One(hook_player)));
        assert_eq!(
            effect.kind,
            terms::EffectKind::Draw(terms::Amount::Fixed(1))
        );
    }
}

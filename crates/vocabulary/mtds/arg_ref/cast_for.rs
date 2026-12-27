use crate::card_text;
use crate::logic;
use crate::terms;

pub fn cast_for(who: terms::ArgRef, cost: logic::Cost) -> logic::Effect {
    card_text::cast_for(terms::AlternativeCost::mana_only(
        terms::KeywordId(""),
        cost,
        terms::ZoneName::Hand,
    ))
    .object_from(who)
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::cost;
    use crate::terms;

    use super::cast_for;

    #[test]
    fn test_usage() {
        let effect = cast_for(THIS.into(), cost![R]);
        assert_eq!(effect.object, Some(THIS.into()));
        assert_eq!(
            effect.kind,
            terms::EffectKind::CastForAlternativeCost(Box::new(terms::AlternativeCost::mana_only(
                terms::KeywordId(""),
                cost![R],
                terms::ZoneName::Hand,
            ),))
        );
    }
}

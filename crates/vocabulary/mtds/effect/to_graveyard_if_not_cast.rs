use crate::logic;
use crate::terms;

pub const fn to_graveyard_if_not_cast(mut effect: logic::Effect) -> logic::Effect {
    if let terms::EffectKind::CastForAlternativeCost(cost) = &mut effect.kind {
        cost.to_graveyard_if_not_cast = true;
    }
    effect
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::cost;
    use crate::terms;

    use super::to_graveyard_if_not_cast;

    #[test]
    fn test_usage() {
        let effect = to_graveyard_if_not_cast(THIS.cast_for(cost![R]));
        assert_eq!(
            effect.kind,
            terms::EffectKind::CastForAlternativeCost(
                Box::new(
                    terms::ActionCost::mana_only(
                        terms::KeywordId(""),
                        cost![R],
                        terms::ZoneName::Hand,
                    )
                    .to_graveyard_if_not_cast(),
                )
            )
        );
        assert_eq!(
            to_graveyard_if_not_cast(crate::card_text::draw(1)).kind,
            terms::EffectKind::Draw(terms::Amount::Fixed(1))
        );
    }
}

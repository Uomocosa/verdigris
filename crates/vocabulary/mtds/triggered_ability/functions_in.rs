use crate::terms;

pub fn functions_in(
    ability: terms::TriggeredAbility,
    zone: impl Into<terms::ZoneName>,
) -> terms::TriggeredAbility {
    let zone = zone.into();
    let mut ability = terms::TriggeredAbility {
        functions_in: Some(zone),
        ..ability
    };
    ability.effect.fill_cast_zone(zone);
    ability
}

#[cfg(test)]
mod tests {
    use crate::ENTER;
    use crate::EXILE;
    use crate::HAND;
    use crate::THIS;
    use crate::YOU;
    use crate::cost;
    use crate::terms;
    use crate::{another, creature};

    use super::functions_in;

    #[test]
    fn test_usage() {
        let ability = functions_in(
            terms::TriggeredAbility {
                pair: None,
                keyword: None,
                event: another(creature()).provided(ENTER).into(),
                intervening_if: None,
                effect: YOU.gain_life(1),
                functions_in: None,
            },
            HAND,
        );
        assert_eq!(ability.functions_in, Some(terms::ZoneName::Hand));
        assert_eq!(ability.effect, YOU.gain_life(1));

        let cast = functions_in(
            terms::TriggeredAbility {
                pair: None,
                keyword: None,
                event: another(creature()).provided(ENTER).into(),
                intervening_if: None,
                effect: YOU.may(THIS.cast_for(cost![R])),
                functions_in: None,
            },
            EXILE,
        );
        assert!(cast.effect.may.is_some());
        let terms::EffectKind::CastForAlternativeCost(alternative) = &cast.effect.kind else {
            panic!("the effect is the cast");
        };
        assert_eq!(alternative.from, Some(terms::ZoneName::Exile));
    }
}

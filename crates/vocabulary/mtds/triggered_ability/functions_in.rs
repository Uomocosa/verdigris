use crate::terms;

pub fn functions_in(
    ability: terms::TriggeredAbility,
    zone: impl Into<terms::ZoneName>,
) -> terms::TriggeredAbility {
    terms::TriggeredAbility {
        functions_in: Some(zone.into()),
        ..ability
    }
}

#[cfg(test)]
mod tests {
    use crate::ENTER;
    use crate::HAND;
    use crate::YOU;
    use crate::another_creature;
    use crate::terms;

    use super::functions_in;

    #[test]
    fn test_usage() {
        let ability = functions_in(
            terms::TriggeredAbility {
                pair: None,
                event: another_creature().provided(ENTER).into(),
                intervening_if: None,
                effect: YOU.gain_life(1),
                functions_in: None,
            },
            HAND,
        );
        assert_eq!(ability.functions_in, Some(terms::ZoneName::Hand));
        assert_eq!(ability.effect, YOU.gain_life(1));
    }
}

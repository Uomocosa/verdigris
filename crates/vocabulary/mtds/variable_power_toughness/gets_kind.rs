use crate::terms;

pub fn gets_kind(power_toughness: terms::VariablePowerToughness) -> terms::EffectKind {
    terms::EffectKind::ModifyVariablePowerToughness {
        power: power_toughness.power,
        toughness: power_toughness.toughness,
    }
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::gets_kind;

    #[test]
    fn test_usage() {
        let boost = terms::VariablePowerToughness {
            power: terms::Amount::Fixed(2),
            toughness: terms::Amount::Fixed(2),
        };
        assert_eq!(
            gets_kind(boost),
            terms::EffectKind::ModifyVariablePowerToughness {
                power: terms::Amount::Fixed(2),
                toughness: terms::Amount::Fixed(2),
            }
        );
    }
}

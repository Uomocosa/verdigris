use crate::terms;

pub const fn gets_kind(power_toughness: terms::PowerToughness) -> terms::EffectKind {
    terms::EffectKind::ModifyPowerToughness {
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
        let boost = terms::PowerToughness {
            power: 2,
            toughness: 1,
        };
        assert_eq!(
            gets_kind(boost),
            terms::EffectKind::ModifyPowerToughness {
                power: 2,
                toughness: 1
            }
        );
    }
}

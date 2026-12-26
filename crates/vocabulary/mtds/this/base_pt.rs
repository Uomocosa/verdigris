use crate::logic;
use crate::terms;

pub fn base_pt(this: terms::This, pt: terms::PowerToughness) -> logic::Lasting {
    this.apply(terms::Modification::Characteristic(
        terms::Layered::SetPowerToughness {
            power: pt.power,
            toughness: pt.toughness,
        },
    ))
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::pt;
    use crate::terms;

    use super::base_pt;

    #[test]
    fn test_usage() {
        let lasting = base_pt(THIS, pt!(0, 0));
        assert_eq!(
            lasting.kind,
            terms::EffectKind::ApplyModification(terms::Modification::Characteristic(
                terms::Layered::SetPowerToughness {
                    power: 0,
                    toughness: 0
                }
            )),
            "613.4b: base power and toughness are set in layer 7b"
        );
        assert_eq!(lasting.object, Some(THIS.into()));
    }
}

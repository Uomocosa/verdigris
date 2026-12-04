use crate::terms;

pub fn of(
    characteristic: terms::Characteristic,
    who: impl Into<terms::Subject>,
) -> terms::CharacteristicOf {
    terms::CharacteristicOf {
        characteristic,
        subject: who.into(),
    }
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use crate::THIS;

    use super::of;

    #[test]
    fn test_usage() {
        assert_eq!(
            of(terms::Characteristic::Power, THIS),
            terms::CharacteristicOf {
                characteristic: terms::Characteristic::Power,
                subject: THIS.into(),
            }
        );
    }
}

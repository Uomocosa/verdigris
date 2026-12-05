use crate::terms;

/// The value a quantity is compared with: a fixed number or another object's characteristic.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ComparisonThreshold {
    Fixed(i32),
    Characteristic(Box<terms::CharacteristicOf>),
}

impl From<i32> for ComparisonThreshold {
    fn from(value: i32) -> Self {
        Self::Fixed(value)
    }
}

impl From<terms::CharacteristicOf> for ComparisonThreshold {
    fn from(value: terms::CharacteristicOf) -> Self {
        Self::Characteristic(Box::new(value))
    }
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::terms;

    use super::ComparisonThreshold;

    #[test]
    fn test_usage() {
        assert_eq!(ComparisonThreshold::from(3), ComparisonThreshold::Fixed(3));
        assert_eq!(
            ComparisonThreshold::from(terms::Characteristic::Power.of(THIS)),
            ComparisonThreshold::Characteristic(Box::new(terms::CharacteristicOf {
                characteristic: terms::Characteristic::Power,
                subject: THIS.into(),
            }))
        );
    }
}

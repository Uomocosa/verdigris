use crate::terms;

/// The value a quantity is compared with: a fixed number, another object's characteristic, or
/// another player's quantity (dethrone 702.105a).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ComparisonThreshold {
    Fixed(i32),
    Characteristic(Box<terms::CharacteristicOf>),
    PlayerQuantity(Box<terms::PlayerQuantityOf>),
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

impl From<terms::PlayerQuantityOf> for ComparisonThreshold {
    fn from(value: terms::PlayerQuantityOf) -> Self {
        Self::PlayerQuantity(Box::new(value))
    }
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::terms;
    use crate::terms::arg_ref::ATTACKED_PLAYER;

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
        assert_eq!(
            ComparisonThreshold::from(terms::PlayerQuantity::Life.of(ATTACKED_PLAYER)),
            ComparisonThreshold::PlayerQuantity(Box::new(terms::PlayerQuantityOf {
                quantity: terms::PlayerQuantity::Life,
                player: ATTACKED_PLAYER.into(),
            }))
        );
    }
}

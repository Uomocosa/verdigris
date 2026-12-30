use crate::logic;
use crate::terms;

pub fn permanent(cost: &logic::Cost) -> Option<terms::PermanentActivation> {
    cost.parts.iter().find_map(|part| match part {
        terms::CostPart::Permanent(permanent) => Some(*permanent),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::permanent;

    #[test]
    fn test_usage() {
        let untap = logic::Cost {
            mana: logic::Mana::default(),
            parts: vec![terms::CostPart::Permanent(
                terms::PermanentActivation::Untap,
            )],
        };
        assert_eq!(permanent(&untap), Some(terms::PermanentActivation::Untap));
        assert_eq!(permanent(&logic::Cost::from(crate::cost![1])), None);
    }
}

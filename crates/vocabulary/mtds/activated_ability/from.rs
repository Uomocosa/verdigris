use crate::terms;

pub fn from(
    mut ability: terms::ActivatedAbility,
    zone: impl Into<terms::ZoneName>,
) -> terms::ActivatedAbility {
    let zone = zone.into();
    match &mut ability {
        terms::ActivatedAbility::Mana { zone: current, .. }
        | terms::ActivatedAbility::Effect { zone: current, .. } => *current = zone,
    }
    ability
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    use super::from;

    #[test]
    fn test_usage() {
        let ability = from(
            card_text::activated(logic::Cost::default(), card_text::draw(1)),
            HAND,
        );
        let terms::ActivatedAbility::Effect { zone, .. } = ability else {
            panic!("the ability has an effect");
        };
        assert_eq!(zone, terms::ZoneName::Hand);
    }
}

use crate::terms;

pub const fn with_limit(
    mut ability: terms::ActivatedAbility,
    limit: terms::ActivationLimit,
) -> terms::ActivatedAbility {
    match &mut ability {
        terms::ActivatedAbility::Mana { .. } => {}
        terms::ActivatedAbility::Effect { instructions, .. } => instructions.limit = limit,
    }
    ability
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    use super::with_limit;

    #[test]
    fn test_usage() {
        let ability = with_limit(
            card_text::activated(logic::Cost::default(), card_text::draw(1)),
            terms::ActivationLimit::Once,
        );
        let terms::ActivatedAbility::Effect { instructions, .. } = ability else {
            panic!("the ability has an effect");
        };
        assert_eq!(instructions.limit, terms::ActivationLimit::Once);
    }
}

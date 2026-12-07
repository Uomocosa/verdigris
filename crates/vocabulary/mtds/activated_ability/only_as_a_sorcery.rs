use crate::terms;

pub const fn only_as_a_sorcery(mut ability: terms::ActivatedAbility) -> terms::ActivatedAbility {
    match &mut ability {
        terms::ActivatedAbility::Mana { timing, .. }
        | terms::ActivatedAbility::Effect { timing, .. } => *timing = terms::Timing::Sorcery,
    }
    ability
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    use super::only_as_a_sorcery;

    #[test]
    fn test_usage() {
        let ability = only_as_a_sorcery(card_text::activated(
            logic::Cost::default(),
            card_text::draw(1),
        ));
        let terms::ActivatedAbility::Effect { timing, .. } = ability else {
            panic!("the ability has an effect");
        };
        assert_eq!(timing, terms::Timing::Sorcery);
    }
}

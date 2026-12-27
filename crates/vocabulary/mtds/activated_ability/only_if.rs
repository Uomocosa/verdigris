use crate::logic;
use crate::terms;

pub fn only_if(
    mut ability: terms::ActivatedAbility,
    condition: impl Into<logic::Condition>,
) -> terms::ActivatedAbility {
    if let terms::ActivatedAbility::Effect { instructions, .. } = &mut ability {
        instructions.only_if = Some(condition.into());
    }
    ability
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    use super::only_if;

    #[test]
    fn test_usage() {
        let ability = only_if(
            card_text::activated(logic::Mana::default(), card_text::draw(1)),
            card_text::always(),
        );
        let terms::ActivatedAbility::Effect { instructions, .. } = ability else {
            panic!("the ability has an effect");
        };
        assert_eq!(instructions.only_if, Some(logic::Condition::True));
    }
}

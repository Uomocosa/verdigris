use magic_vocabulary::logic;

use crate::abilities;
use crate::cards;

pub fn with_ability(
    mut characteristics: cards::Characteristics,
    ability: &logic::Ability,
) -> cards::Characteristics {
    match ability {
        logic::Ability::Spell(effect) => characteristics.spell_ability = Some((**effect).clone()),
        logic::Ability::Triggered(triggered) => {
            characteristics.triggered_abilities.push((**triggered).clone());
        }
        logic::Ability::Activated(activated) => {
            characteristics.activated_abilities.push((**activated).clone());
        }
        logic::Ability::Static(abilities::StaticAbility::Keyword(keyword)) => {
            if !keyword.is_redundant() || !characteristics.keywords.contains(keyword) {
                characteristics.keywords.push(keyword.clone());
            }
        }
        logic::Ability::Static(abilities::StaticAbility::Continuous(continuous)) => {
            characteristics.continuous_abilities.push((**continuous).clone());
        }
        logic::Ability::Static(abilities::StaticAbility::Replacement(replacement)) => {
            characteristics.replacement_abilities.push(replacement.clone());
        }
    }
    characteristics
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::logic;

    use crate::cards;
    use crate::cost;
    use crate::keywords;
    use crate::pt;
    use crate::statics;

    use super::with_ability;

    #[test]
    fn test_usage() {
        let bears = cards::creature("Grizzly Bears", cost![1, G], pt!(2, 2));
        let characteristics = cards::Characteristics::from_printed(&bears, true);
        let flying = with_ability(
            characteristics.clone(),
            &logic::Ability::from(keywords::flying()),
        );
        assert_eq!(flying.keywords, vec![keywords::flying()]);
        assert_eq!(flying.activated_abilities, Vec::new());
        assert_eq!(flying.continuous_abilities, Vec::new());
        let activated = magic_vocabulary::card_text::tap_add(logic::ManaType::Colorless);
        let tapped = with_ability(
            characteristics.clone(),
            &logic::Ability::from(activated.clone()),
        );
        assert_eq!(tapped.activated_abilities, vec![activated]);
        assert_eq!(tapped.keywords, Vec::new());
        let continuous =
            statics::all(magic_vocabulary::card_text::creature()).gain(keywords::flying());
        let with_continuous = with_ability(
            characteristics.clone(),
            &logic::Ability::from(continuous.clone()),
        );
        assert_eq!(with_continuous.continuous_abilities, vec![continuous]);
        let replacement = magic_vocabulary::card_text::statics::enter_tapped();
        let with_replacement =
            with_ability(characteristics, &logic::Ability::from(replacement.clone()));
        assert_eq!(with_replacement.replacement_abilities, vec![replacement]);
    }
}

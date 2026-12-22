use crate::logic;
use crate::terms;

pub fn prototyped_definition(
    ability: &terms::PrototypeAbility,
    printed: &logic::CardDefinition,
) -> logic::CardDefinition {
    let mut prototyped = printed.clone();
    prototyped.cost = ability.cost;
    prototyped.stated_colors.clear();
    prototyped.power_toughness = Some(ability.power_toughness);
    prototyped
}

#[cfg(test)]
mod tests {
    use crate::card_text::cards;
    use crate::cost;
    use crate::logic;
    use crate::pt;
    use crate::terms;

    use super::prototyped_definition;

    #[test]
    fn test_usage() {
        let ability = terms::PrototypeAbility::new(
            terms::KeywordId("702.160a/prototype"),
            cost![3, G, G],
            pt!(3, 5),
        );
        let printed = cards::artifact_creature("Rust Goliath", cost![10], pt!(10, 10));
        let prototyped = prototyped_definition(&ability, &printed);
        assert_eq!(prototyped.cost, cost![3, G, G]);
        assert_eq!(prototyped.power_toughness, Some(pt!(3, 5)));
        assert_eq!(prototyped.colors(), vec![terms::Color::Green]);
        assert_eq!(
            prototyped.type_line.types,
            vec![terms::CardType::Artifact, terms::CardType::Creature],
            "718.5: other characteristics remain the same"
        );
        assert_eq!(
            printed.cost,
            cost![10],
            "718.4: the printed card is unchanged"
        );
        let _ = logic::Cost::default();
    }
}

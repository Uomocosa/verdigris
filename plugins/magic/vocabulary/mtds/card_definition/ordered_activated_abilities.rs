use crate::logic;
use crate::terms;

pub fn ordered_activated_abilities(
    definition: &logic::CardDefinition,
) -> Vec<terms::ActivatedAbility> {
    let mut abilities: Vec<terms::ActivatedAbility> =
        definition.activated_abilities().cloned().collect();
    abilities.extend(
        logic::Keyword::instances_in_order(definition.keywords().collect())
            .into_iter()
            .flat_map(|(keyword, current)| keyword.abilities_with_instance(current))
            .filter_map(|modification| match modification {
                terms::Modification::Activated(ability) => Some(*ability),
                _ => None,
            }),
    );
    abilities
}

#[cfg(test)]
mod tests {
    use crate::card_text::cards;
    use crate::logic;
    use crate::terms;

    use crate::THIS;
    use crate::card_text;
    use crate::cost;
    use crate::testing::HATEFLAYER;

    use super::ordered_activated_abilities;

    #[test]
    fn test_usage() {
        let bears = cards::creature(
            "Grizzly Bears",
            logic::Mana {
                generic: 1,
                green: 1,
                ..logic::Mana::default()
            },
            terms::PowerToughness {
                power: 2,
                toughness: 2,
            },
        );
        assert_eq!(ordered_activated_abilities(&bears), Vec::new());

        let hateflayer = (HATEFLAYER.definition)();
        let abilities = ordered_activated_abilities(&hateflayer);
        assert_eq!(abilities.len(), 1);
        let terms::ActivatedAbility::Effect { cost, effect, .. } = &abilities[0] else {
            panic!("Hateflayer's ability has a cost and an effect");
        };
        assert_eq!(
            *cost,
            logic::Cost {
                mana: cost![2, R],
                parts: vec![terms::CostPart::Permanent(
                    terms::PermanentActivation::Untap
                )],
            }
        );
        assert_eq!(
            effect.kind,
            terms::EffectKind::Damage(terms::Amount::Characteristic(card_text::power().of(THIS)))
        );
        assert_eq!(
            effect.target,
            Some(card_text::target(1, card_text::any_target()))
        );
    }
}

use crate::logic;
use crate::terms;

pub fn activated_abilities(
    definition: &logic::CardDefinition,
) -> impl Iterator<Item = &terms::ActivatedAbility> {
    definition.text.iter().filter_map(|ability| match ability {
        logic::Ability::Activated(activated) => Some(activated.as_ref()),
        _ => None,
    })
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

    use super::activated_abilities;

    #[test]
    fn test_usage() {
        let ability = card_text::tap_add(logic::ManaType::Colorless);
        let definition =
            cards::land("Reliquary Tower", []).abilities([logic::Ability::from(ability.clone())]);
        assert_eq!(
            activated_abilities(&definition).cloned().collect::<Vec<_>>(),
            [ability]
        );
        let bears = cards::creature(
            "Grizzly Bears",
            logic::Cost {
                generic: 1,
                green: 1,
                ..logic::Cost::default()
            },
            terms::PowerToughness {
                power: 2,
                toughness: 2,
            },
        );
        assert_eq!(activated_abilities(&bears).count(), 0);
        let hateflayer = (HATEFLAYER.definition)();
        let abilities = activated_abilities(&hateflayer).cloned().collect::<Vec<_>>();
        assert_eq!(abilities.len(), 1);
        let terms::ActivatedAbility::Effect { cost, effect, .. } = &abilities[0] else {
            panic!("Hateflayer's ability has a cost and an effect");
        };
        assert_eq!(
            *cost,
            terms::ActivationCost {
                mana: cost![2, R],
                permanent: Some(terms::PermanentActivation::Untap),
                self_cost: None,
                tap_others: None,
                return_to_hand: None,
                exile_materials: None,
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

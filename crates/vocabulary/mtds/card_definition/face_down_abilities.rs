use crate::logic;
use crate::terms;

pub fn face_down_abilities(definition: &logic::CardDefinition) -> Vec<terms::FaceDownAbility> {
    let mut abilities: Vec<terms::FaceDownAbility> = Vec::new();
    let mut instances: std::collections::HashMap<terms::KeywordId, u32> =
        std::collections::HashMap::new();
    for keyword in definition.keywords() {
        let instance = instances.entry(keyword.id).or_insert(0);
        let current = *instance;
        *instance = current.saturating_add(1);
        let modifications = keyword.abilities_with_instance(current);
        let mut cast: Option<&terms::AlternativeCost> = None;
        let mut turn_up: Option<&terms::AlternativeCost> = None;
        for modification in &modifications {
            let terms::Modification::CastingCost(casting) = modification else {
                continue;
            };
            let terms::CastingCost::Alternative(alternative) = &**casting else {
                continue;
            };
            if alternative.listed.is_some() {
                cast = Some(alternative);
            }
            if alternative.turn_up_cost.is_some() {
                turn_up = Some(alternative);
            }
        }
        let (Some(cast), Some(turn_up)) = (cast, turn_up) else {
            continue;
        };
        abilities.push(terms::FaceDownAbility {
            id: keyword.id,
            cast_cost: cast.mana,
            turn_up_cost: turn_up.turn_up_cost.unwrap_or_default(),
            turn_up_cause: terms::EventId(*keyword.id),
            listed: cast.listed.clone().unwrap_or_default(),
        });
    }
    abilities
}

#[cfg(test)]
mod tests {
    use crate::card_text::cards;
    use crate::cost;
    use crate::keywords;
    use crate::logic;
    use crate::terms;

    use super::face_down_abilities;

    #[test]
    fn test_usage() {
        let plain = cards::creature(
            "Grizzly Bears",
            logic::Cost::default(),
            terms::PowerToughness {
                power: 2,
                toughness: 2,
            },
        );
        assert_eq!(face_down_abilities(&plain), Vec::new());
        let with_morph = plain.clone().keyword(keywords::morph(cost![2]));
        assert_eq!(
            face_down_abilities(&with_morph),
            vec![terms::FaceDownAbility {
                id: terms::KeywordId("702.37a/morph"),
                cast_cost: cost![3],
                turn_up_cost: cost![2],
                turn_up_cause: terms::EventId("702.37a/morph"),
                listed: terms::FaceDownCharacteristics::default(),
            }],
            "702.37a: morph says the cast as a 2/2 face-down creature and its turn-up cost"
        );
        let with_disguise = plain.clone().keyword(keywords::disguise(cost![3, G]));
        assert_eq!(
            face_down_abilities(&with_disguise),
            vec![terms::FaceDownAbility {
                id: terms::KeywordId("702.168a/disguise"),
                cast_cost: cost![3],
                turn_up_cost: cost![3, G],
                turn_up_cause: terms::EventId("702.168a/disguise"),
                listed: terms::FaceDownCharacteristics::default().keyword(keywords::ward(cost![2])),
            }],
            "702.168a: disguise reads back with ward {{2}} listed"
        );
        let with_megamorph = plain.keyword(keywords::megamorph(cost![1, G]));
        assert_eq!(
            face_down_abilities(&with_megamorph),
            vec![terms::FaceDownAbility {
                id: terms::KeywordId("702.37b/megamorph"),
                cast_cost: cost![3],
                turn_up_cost: cost![1, G],
                turn_up_cause: terms::EventId("702.37b/megamorph"),
                listed: terms::FaceDownCharacteristics::default(),
            }],
            "702.37b: megamorph casts and turns up as morph does; its counter is its printed \
             turned-face-up replacement, read by turned_up_modifications"
        );
    }
}

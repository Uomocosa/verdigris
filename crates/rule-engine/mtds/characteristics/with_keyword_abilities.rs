use crate::abilities;
use crate::cards;
use crate::effects;

pub fn with_keyword_abilities(
    mut characteristics: cards::Characteristics,
) -> cards::Characteristics {
    let mut instances: std::collections::HashMap<vocabulary::terms::KeywordId, u32> =
        std::collections::HashMap::new();
    let mut granted: Vec<effects::Modification> = Vec::new();
    for keyword in &characteristics.keywords {
        let instance = instances.entry(keyword.id).or_insert(0);
        let current = *instance;
        *instance = current.saturating_add(1);
        granted.extend(keyword.abilities_with_instance(current));
    }
    let mut before_own: Vec<vocabulary::logic::Effect> = Vec::new();
    let mut after_own: Vec<vocabulary::logic::Effect> = Vec::new();
    for modification in granted {
        match modification {
            effects::Modification::Triggered(ability) => {
                characteristics.triggered_abilities.push(*ability);
            }
            effects::Modification::Activated(ability) => {
                characteristics.activated_abilities.push(*ability);
            }
            effects::Modification::Continuous(continuous) => {
                characteristics.continuous_abilities.push(*continuous);
            }
            effects::Modification::SpellBefore(effect) => before_own.push(*effect),
            effects::Modification::Spell(effect) => after_own.push(*effect),
            effects::Modification::Characteristic(_)
            | effects::Modification::Rule(_)
            | effects::Modification::TextChange(_)
            | effects::Modification::CastingCost(_) => {}
        }
    }
    let own = characteristics.spell_ability.take();
    let mut spell_ability: Option<vocabulary::logic::Effect> = None;
    for effect in before_own.into_iter().chain(own).chain(after_own) {
        spell_ability = Some(match spell_ability {
            Some(combined) => combined.append_last(effect),
            None => effect,
        });
    }
    characteristics.spell_ability = spell_ability;
    let mut pairs = abilities::PairNumbering::default();
    pairs.number_replacement_pairs(&mut characteristics.continuous_abilities);
    let mut opened_pairs: Vec<vocabulary::terms::LinkPair> = Vec::new();
    let mut referring: Vec<bool> = Vec::new();
    for ability in &mut characteristics.triggered_abilities {
        let effects: Vec<&vocabulary::logic::Effect> =
            std::iter::successors(Some(&ability.effect), |node| node.then.as_deref()).collect();
        let refers = ability.event.joins_this_way()
            || effects.iter().any(|node| {
                node.object == Some(vocabulary::terms::ArgRef::ExiledByPair)
                    || node.affected
                        == Some(vocabulary::terms::Subject::One(
                            vocabulary::terms::ArgRef::ExiledByPair,
                        ))
            });
        let exiles = effects.iter().any(|node| {
            matches!(
                node.kind,
                vocabulary::terms::EffectKind::Exile
                    | vocabulary::terms::EffectKind::ExileObjects(_)
            )
        });
        referring.push(refers);
        if refers && let Some(pair) = pairs.open {
            ability.pair = Some(pair);
        } else if exiles {
            let pair = pairs.open_pair();
            opened_pairs.push(pair);
            ability.pair = Some(pair);
        }
    }
    if let Some(first) = opened_pairs.first().copied() {
        for (ability, refers) in characteristics.triggered_abilities.iter_mut().zip(&referring) {
            if *refers && ability.pair.is_none() {
                ability.pair = Some(first);
            }
        }
    }
    characteristics
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::cost;
    use crate::pt;
    use crate::testing;

    use super::with_keyword_abilities;

    #[test]
    fn test_usage() {
        let bears = cards::creature("Grizzly Bears", cost![1, G], pt!(2, 2));
        let characteristics = cards::Characteristics::from_printed(&bears, true);
        assert_eq!(
            with_keyword_abilities(characteristics.clone()),
            characteristics
        );
        let splitter = (testing::BONESPLITTER.definition)();
        let expanded =
            with_keyword_abilities(cards::Characteristics::from_printed(&splitter, true));
        assert_eq!(
            expanded.activated_abilities.len(),
            1,
            "Bonesplitter's equip appears once in activated_abilities"
        );
        assert_eq!(
            expanded.activated_abilities,
            splitter.ordered_activated_abilities()
        );
    }
}

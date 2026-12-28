use crate::abilities;
use crate::cards;
use crate::effects;

pub fn with_keyword_abilities(
    mut characteristics: cards::Characteristics,
) -> cards::Characteristics {
    let mut instances: std::collections::HashMap<vocabulary::terms::KeywordId, u32> =
        std::collections::HashMap::new();
    let spell_place = characteristics.keywords_before_spell_ability;
    let mut granted: Vec<(usize, effects::Modification)> = Vec::new();
    let present = characteristics.keywords.clone();
    for (place, keyword) in characteristics.keywords.iter().enumerate() {
        let keyword = keyword.clone().with_present_text(&present);
        let instance = instances.entry(keyword.id).or_insert(0);
        let current = *instance;
        *instance = current.saturating_add(1);
        granted.extend(
            keyword
                .abilities_with_instance(current)
                .into_iter()
                .map(|modification| (place, modification)),
        );
    }
    let mut before_own: Vec<vocabulary::logic::Effect> = Vec::new();
    let mut after_own: Vec<vocabulary::logic::Effect> = Vec::new();
    for (place, modification) in granted {
        match modification {
            effects::Modification::Triggered(ability) => {
                characteristics.triggered_abilities.push(*ability);
            }
            effects::Modification::Activated(ability) => {
                characteristics.activated_abilities.push(*ability);
            }
            effects::Modification::AnyTime(any_time) => {
                characteristics.any_time_abilities.push(*any_time);
            }
            effects::Modification::StateBased(state_based) => {
                characteristics.state_based_abilities.push(*state_based);
            }
            effects::Modification::TurnBased(turn_based) => {
                characteristics.turn_based_abilities.push(*turn_based);
            }
            effects::Modification::SectorChoice(sector_choice) => {
                characteristics.sector_choices.push(*sector_choice);
            }
            effects::Modification::Banding(banding) => {
                characteristics.bandings.push(*banding);
            }
            effects::Modification::Continuous(continuous) => {
                characteristics.continuous_abilities.push(*continuous);
            }
            effects::Modification::Spell(effect) => {
                if place < spell_place {
                    before_own.push(*effect);
                } else {
                    after_own.push(*effect);
                }
            }
            effects::Modification::Characteristic(_)
            | effects::Modification::Rule(_)
            | effects::Modification::TextChange(_)
            | effects::Modification::ModeCount(_)
            | effects::Modification::Targets(_)
            | effects::Modification::MayBeCommanderWith(_)
            | effects::Modification::MayPayBy { .. }
            | effects::Modification::CastBothHalves(_)
            | effects::Modification::Splice(_)
            | effects::Modification::RevealCompanion(_)
            | effects::Modification::SecretlyChosenNames(_)
            | effects::Modification::SpecialAction(_)
            | effects::Modification::Cost(_) => {}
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
    pairs.number_trigger_pairs(&mut characteristics.triggered_abilities);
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

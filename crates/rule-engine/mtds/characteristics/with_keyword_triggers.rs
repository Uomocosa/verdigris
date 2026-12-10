use crate::cards;
use crate::effects;

pub fn with_keyword_triggers(
    mut characteristics: cards::Characteristics,
) -> cards::Characteristics {
    let granted: Vec<_> = characteristics
        .keywords
        .iter()
        .flat_map(vocabulary::logic::Keyword::abilities)
        .filter_map(|modification| match modification {
            effects::Modification::Triggered(ability) => Some(*ability),
            effects::Modification::Characteristic(_)
            | effects::Modification::Rule(_)
            | effects::Modification::Continuous(_)
            | effects::Modification::Activated(_) => None,
        })
        .collect();
    characteristics.triggered_abilities.extend(granted);
    characteristics
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::cost;
    use crate::pt;

    use super::with_keyword_triggers;

    #[test]
    fn test_usage() {
        let bears = cards::creature("Grizzly Bears", cost![1, G], pt!(2, 2));
        let characteristics = cards::Characteristics::from_printed(&bears, true);
        assert_eq!(
            with_keyword_triggers(characteristics.clone()),
            characteristics
        );
    }
}

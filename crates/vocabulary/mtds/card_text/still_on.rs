use crate::logic;
use crate::terms;

pub fn still_on(text: &terms::CardText, present: &[logic::Keyword]) -> terms::CardText {
    if text.index == usize::MAX {
        return text.clone();
    }
    let lost = |ability: &logic::Ability| match ability {
        logic::Ability::Static(terms::StaticAbility::Keyword(keyword)) => {
            !present.contains(keyword)
        }
        _ => false,
    };
    if !text.text.iter().any(lost) {
        return text.clone();
    }
    let mut kept: Vec<logic::Ability> = Vec::new();
    let mut index = usize::MAX;
    for (position, ability) in text.text.iter().enumerate() {
        if lost(ability) {
            continue;
        }
        if position == text.index {
            index = kept.len();
        }
        kept.push(ability.clone());
    }
    if index == usize::MAX {
        return terms::CardText::default();
    }
    terms::CardText::at(std::sync::Arc::new(kept), index)
}

#[cfg(test)]
mod tests {
    use super::still_on;
    use crate::keywords;
    use crate::logic;
    use crate::terms;
    use std::sync::Arc;

    #[test]
    fn test_usage() {
        let text = Arc::new(vec![
            logic::Ability::from(keywords::backup(1)),
            logic::Ability::from(keywords::flying()),
            logic::Ability::from(keywords::vigilance()),
        ]);
        let at_backup = terms::CardText::at(text, 0);
        let still = still_on(&at_backup, &[keywords::backup(1), keywords::vigilance()]);
        assert_eq!(
            still.below(),
            terms::Abilities(vec![logic::Ability::from(keywords::vigilance())]),
            "702.165a: flying, lost by an ability-removing effect (613.1f), is not below backup on this object"
        );
        assert_eq!(
            still_on(
                &at_backup,
                &[
                    keywords::backup(1),
                    keywords::flying(),
                    keywords::vigilance()
                ]
            ),
            at_backup,
            "nothing lost: the text is unchanged"
        );
        assert_eq!(
            still_on(&at_backup, &[keywords::vigilance()]),
            terms::CardText::default(),
            "this ability itself is gone: no text remains to read"
        );
    }
}

use magic_vocabulary::logic::CardDefinition;

use crate::plugins;

pub fn add(known: &mut plugins::KnownCards, definition: CardDefinition) -> Result<(), String> {
    if definition.name.is_empty() {
        return Err(String::from("a card with no name cannot be added"));
    }
    for existing in &known.cards {
        for name in existing.names() {
            if name.is_empty() {
                continue;
            }
            if definition.names().iter().any(|other| other.as_str() == name.as_str()) {
                return Err(format!(
                    "\"{}\" already exists. Use cards.replace(..) to make a new version of it, or give your card another name.",
                    name.as_str()
                ));
            }
        }
    }
    known.cards.push(definition);
    Ok(())
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::logic::CardDefinition;

    use crate::plugins::KnownCards;
    use crate::testing::GRIZZLY_BEARS;

    use super::add;

    #[test]
    fn test_usage() {
        let bears = CardDefinition::from(GRIZZLY_BEARS);
        let mut known = KnownCards::from(vec![bears.clone()]);
        assert!(add(&mut known, bears).is_err_and(|error| error.contains("Grizzly Bears")));
        assert_eq!(known.as_slice().len(), 1, "a refused add changed nothing");
    }
}

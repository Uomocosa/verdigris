use crate::plugins;

pub fn remove(known: &mut plugins::KnownCards, name: &str) -> Result<(), String> {
    if let Some(position) = plugins::KnownCards::position_in(known, name) {
        known.cards.remove(position);
        Ok(())
    } else {
        Err(format!(
            "\"{name}\" is not a known card; there is nothing to remove. Check the name."
        ))
    }
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::logic::CardDefinition;

    use crate::plugins::KnownCards;
    use crate::testing::GRIZZLY_BEARS;

    use super::remove;

    #[test]
    fn test_usage() {
        let bears = CardDefinition::from(GRIZZLY_BEARS);
        let mut known = KnownCards::from(vec![bears]);
        remove(&mut known, "Grizzly Bears").unwrap();
        assert_eq!(known.as_slice(), []);
        assert!(remove(&mut known, "Grizzly Bears").is_err());
    }
}

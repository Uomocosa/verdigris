use magic_vocabulary::logic::{CardRequest, Cards};

use crate::mtds;
use crate::plugins;

pub fn apply(known: &mut plugins::KnownCards, cards: &Cards) -> Result<(), String> {
    let mut next = known.clone();
    for request in &cards.requests {
        let applied = match request {
            CardRequest::Add(definition) => {
                mtds::known_cards::add::add(&mut next, definition.clone())
            }
            CardRequest::Replace(definition) => {
                mtds::known_cards::replace::replace(&mut next, definition.clone())
            }
            CardRequest::Remove(name) => mtds::known_cards::remove::remove(&mut next, name),
        };
        applied?;
    }
    *known = next;
    Ok(())
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::logic::{CardDefinition, Cards};

    use crate::plugins::KnownCards;
    use crate::testing::GRIZZLY_BEARS;

    use super::apply;

    #[test]
    fn test_usage() {
        let bears = CardDefinition::from(GRIZZLY_BEARS);
        let mut known = KnownCards::from(vec![bears]);
        let mut plugin = Cards::default();
        plugin.remove("Grizzly Bears");
        plugin.remove("Grizzly Bears");
        let before = known.clone();
        assert!(apply(&mut known, &plugin).is_err());
        assert_eq!(known, before, "a failing plugin leaves nothing");
    }
}

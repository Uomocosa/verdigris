use magic_vocabulary::logic::CardDefinition;

use crate::plugins;

pub fn replace(known: &mut plugins::KnownCards, definition: CardDefinition) -> Result<(), String> {
    let front = definition.names().first().map_or_else(String::new, |name| name.to_string());
    if front.is_empty() {
        return Err(String::from("a card with no name cannot replace another"));
    }
    let mut position = plugins::KnownCards::position_in(known, &front);
    if position.is_none() {
        for (index, existing) in known.cards.iter().enumerate() {
            let clashes = existing
                .names()
                .iter()
                .any(|name| definition.names().iter().any(|other| other == name));
            if clashes {
                position = Some(index);
                break;
            }
        }
    }
    if let Some(position) = position {
        for (index, existing) in known.cards.iter().enumerate() {
            if index == position {
                continue;
            }
            for name in existing.names() {
                if name.is_empty() {
                    continue;
                }
                let clashes = definition
                    .names()
                    .iter()
                    .any(|other| !other.is_empty() && other.as_str() == name.as_str());
                if clashes {
                    let other_name =
                        existing.names().first().map_or_else(String::new, |face| face.to_string());
                    return Err(format!(
                        "replacing \"{front}\" would leave it and \"{other_name}\" sharing the name \"{}\". Give the new version's faces names no other known card has.",
                        name.as_str()
                    ));
                }
            }
        }
        return known.cards.get_mut(position).map_or_else(
            || Err(String::from("the card to replace vanished")),
            |slot| {
                *slot = definition;
                Ok(())
            },
        );
    }
    Err(format!(
        "\"{front}\" is not a known card. Use cards.add(..) to add it, or check the name."
    ))
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::logic::CardDefinition;
    use magic_vocabulary::prelude::*;

    use crate::plugins::KnownCards;
    use crate::testing::GRIZZLY_BEARS;

    use super::replace;

    #[test]
    fn test_usage() {
        let bears = CardDefinition::from(GRIZZLY_BEARS);
        let mut known = KnownCards::from(vec![bears.clone()]);
        let bigger = card! {
            cards::creature("Grizzly Bears", cost![1, G], pt!(3, 3));
        };
        replace(&mut known, bigger.clone()).unwrap();
        assert_eq!(known.as_slice(), [bigger]);
        let unknown = card! {
            cards::creature("Moss Librarian", cost![1, G], pt!(1, 3));
        };
        let mut known = KnownCards::from(vec![bears]);
        assert!(replace(&mut known, unknown).is_err_and(|error| error.contains("Moss Librarian")));
    }
}

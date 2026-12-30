use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;
use magic_vocabulary::logic::{CardDefinition, Cards};

#[derive(Debug, Clone, Default, PartialEq, Eq, Deref)]
pub struct KnownCards {
    pub(crate) cards: Vec<CardDefinition>,
}

impl From<Vec<CardDefinition>> for KnownCards {
    fn from(cards: Vec<CardDefinition>) -> Self {
        Self { cards }
    }
}

#[atomic_delegates]
impl KnownCards {
    pub fn add(&mut self, definition: CardDefinition) -> Result<(), String> {}

    pub fn replace(&mut self, definition: CardDefinition) -> Result<(), String> {}

    pub fn remove(&mut self, name: &str) -> Result<(), String> {}

    pub fn apply(&mut self, cards: &Cards) -> Result<(), String> {}
}

#[rustfmt::skip]
impl KnownCards {
    #[must_use] pub fn get(&self, name: &str) -> Option<&CardDefinition> { Self::position_in(self, name).and_then(|position| self.cards.get(position)) }
}

impl KnownCards {
    pub(crate) fn position_in(known: &Self, name: &str) -> Option<usize> {
        for (position, card) in known.cards.iter().enumerate() {
            if card.names().iter().any(|face| face.as_str() == name) {
                return Some(position);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::logic::{CardDefinition, CardRequest, Cards};
    use magic_vocabulary::prelude::*;

    use super::KnownCards;
    use crate::testing::{GRIZZLY_BEARS, LIGHTNING_BOLT};

    #[test]
    fn test_usage() {
        fn face(name: &str) -> magic_vocabulary::logic::CardFace {
            let card = card! {
                cards::creature(name, cost![1], pt!(1, 1));
            };
            card.front().clone()
        }

        fn bears() -> CardDefinition {
            CardDefinition::from(GRIZZLY_BEARS)
        }

        fn bolt() -> CardDefinition {
            CardDefinition::from(LIGHTNING_BOLT)
        }

        fn bolt_v2() -> CardDefinition {
            card! {
                cards::instant("Lightning Bolt", cost![R])
                    .spell(THIS.deal(damage(4)).to(target(1, any_target())));
            }
        }

        fn bolt_v3() -> CardDefinition {
            card! {
                cards::instant("Lightning Bolt", cost![R])
                    .spell(THIS.deal(damage(5)).to(target(1, any_target())));
            }
        }

        fn moss() -> CardDefinition {
            card! {
                cards::creature("Moss Librarian", cost![1, G], pt!(1, 3));
                when(THIS.provided(ENTER), |_| YOU.mill(3)),
            }
        }

        let mut known = KnownCards::from(vec![bears(), bolt()]);
        assert_eq!(known.get("Grizzly Bears"), Some(&bears()));
        let mut unnamed = bears();
        unnamed.name = magic_vocabulary::terms::CardName::from(String::new());

        known.add(moss()).unwrap();
        assert!(known.get("Moss Librarian").is_some());

        let refused = known.add(bolt());
        assert_eq!(
            refused,
            Err(String::from(
                "\"Lightning Bolt\" already exists. Use cards.replace(..) to make a new version of it, or give your card another name."
            ))
        );

        let new_bolt = bolt_v2();
        known.replace(new_bolt.clone()).unwrap();
        assert_eq!(known.get("Lightning Bolt"), Some(&new_bolt));

        let bears_with_bolts_back = CardDefinition::DoubleFaced {
            kind: magic_vocabulary::logic::DoubleFacedKind::Nonmodal,
            front: Box::new(face("Grizzly Bears")),
            back: Box::new(face("Lightning Bolt")),
            up: magic_vocabulary::terms::Face::Front,
        };
        let refused = known.replace(bears_with_bolts_back);
        assert!(
            refused.as_ref().is_err_and(
                |error| error.contains("Grizzly Bears") && error.contains("Lightning Bolt")
            ),
            "replace whose other face names another known card names both cards: {refused:?}"
        );
        assert_eq!(known.get("Grizzly Bears"), Some(&bears()));
        assert_eq!(known.get("Lightning Bolt"), Some(&new_bolt));

        let lantern = card! {
            CardDefinition::from_artifact("Quiet Lantern", cost![2]);
            all(creature() & controlled_by(YOU)).get(pt!(+0, +1)),
        };
        let refused = known.replace(lantern);
        assert!(
            refused.as_ref().is_err_and(|error| error.contains("Quiet Lantern")),
            "replace unknown names the card: {refused:?}"
        );

        known.remove("Moss Librarian").unwrap();
        assert!(known.get("Moss Librarian").is_none());
        let refused = known.remove("Moss Librarian");
        assert!(
            refused.as_ref().is_err_and(|error| error.contains("Moss Librarian")),
            "remove unknown names it: {refused:?}"
        );

        let mut plugin = Cards::default();
        plugin.add(moss());
        plugin.remove("No Such Card");
        let before = known.clone();
        assert!(known.apply(&plugin).is_err());
        assert_eq!(known, before, "the failed plugin's add did not stay");

        let mut first = Cards::default();
        first.replace(bolt());
        known.apply(&first).unwrap();
        let second_bolt = bolt_v3();
        let mut second = Cards::default();
        second.replace(second_bolt.clone());
        known.apply(&second).unwrap();
        assert_eq!(known.get("Lightning Bolt"), Some(&second_bolt));

        let mut via_wire = Cards::default();
        via_wire.add(moss());
        via_wire.requests.push(CardRequest::Remove(magic_vocabulary::terms::CardName(
            String::from("Grizzly Bears"),
        )));
        let bytes = postcard::to_allocvec(&via_wire).unwrap();
        let read: Cards = postcard::from_bytes(&bytes).unwrap();
        assert_eq!(read, via_wire);
    }
}

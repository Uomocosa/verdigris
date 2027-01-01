use crate::Object;
use crate::Player;
use magic_vocabulary::logic::{Action, Outcome, PutObjects};
use magic_vocabulary::terms;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Each<I> {
    pub(crate) items: Vec<I>,
    pub(crate) failed: bool,
}

impl<I> Each<I> {
    #[must_use]
    pub const fn new(items: Vec<I>) -> Self {
        Self {
            items,
            failed: false,
        }
    }

    #[must_use]
    pub const fn failed() -> Self {
        Self {
            items: Vec::new(),
            failed: true,
        }
    }
}

impl<I> Each<I> {
    #[must_use]
    pub fn with<F>(mut self, keep: F) -> Self
    where
        F: Fn(&I) -> bool,
    {
        if !self.failed {
            self.items.retain(|item| keep(item));
        }
        self
    }
}

#[rustfmt::skip]
impl Each<Player> {
    #[must_use] pub fn lose_the_game(self) -> Outcome { self.items.into_iter().map(|player| player.lose_the_game()).collect() }
}

impl Each<Object> {
    #[must_use]
    pub fn put_into(self, zone: terms::Zone) -> Outcome {
        if self.failed {
            return Outcome::nothing();
        }
        let objects = PutObjects::Cards(self.items.iter().map(Object::entity).collect());
        Outcome {
            actions: vec![Action::Put { objects, zone }],
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use magic_vocabulary::terms;

    use crate::Object;
    use crate::ObjectSnapshot;
    use crate::Player;
    use crate::each::Each;

    #[test]
    fn test_usage() {
        let snapshot = |handle, toughness| ObjectSnapshot {
            handle,
            names: Vec::new(),
            controller: 1,
            toughness: Some(toughness),
            loyalty: None,
            world_since: None,
            tapped: false,
        };
        let players = Each::new(vec![
            Player::new(terms::PlayerId(Entity::from_bits(1)), 0, Vec::new()),
            Player::new(terms::PlayerId(Entity::from_bits(2)), 5, Vec::new()),
        ]);
        let outcome = players.with(|player| player.life() <= 0).lose_the_game();
        assert_eq!(outcome.actions.len(), 1);
        let creatures = Each::new(vec![
            Object::new(&snapshot(10, 0)),
            Object::new(&snapshot(11, 2)),
        ]);
        let outcome = creatures
            .with(|creature| creature.toughness() <= 0)
            .put_into(magic_vocabulary::prelude::GRAVEYARD.of(magic_vocabulary::prelude::OWNER));
        assert_eq!(outcome.actions.len(), 1);
        let failed: Each<Player> = Each::failed();
        assert!(failed.lose_the_game().is_empty());
    }
}

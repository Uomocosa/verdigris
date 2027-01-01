use derive_more::Deref;
use magic_vocabulary::logic::Outcome;
use magic_vocabulary::logic::event::Event;

use crate::events::Events;
use crate::traits::heard::Heard;

#[derive(Deref)]
pub struct ListedRule(Box<dyn Fn(&Events) -> Outcome + Send + Sync>);

impl ListedRule {
    #[must_use]
    pub fn new<E, F>(rule: F) -> Self
    where
        E: Heard + Event,
        F: Fn(&E) -> Outcome + Send + Sync + 'static,
    {
        Self(Box::new(move |events| {
            events.resolve::<E>().iter().map(&rule).collect()
        }))
    }
}

#[rustfmt::skip]
impl ListedRule {
    #[must_use] pub fn answer(&self, events: &Events) -> Outcome { (**self)(events) }
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::events::LoseLife;
    use magic_vocabulary::logic::{EventById, Outcome};
    use magic_vocabulary::terms;

    use crate::events::Events;
    use crate::listed_rule::ListedRule;

    #[test]
    fn test_usage() {
        fn lose(loss: &LoseLife) -> Outcome {
            loss.player.life().decrease(loss.amount)
        }
        let player = terms::PlayerId(bevy::prelude::Entity::from_bits(1));
        let events = Events {
            events: vec![EventById::lose_life(player, 3)],
        };
        assert_eq!(ListedRule::new(lose).answer(&events).actions.len(), 1);
    }
}

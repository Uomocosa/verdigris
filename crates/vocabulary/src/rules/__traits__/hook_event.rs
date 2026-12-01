use crate::rules;
use crate::terms;

pub trait HookEvent: Clone + Send + Sync + 'static {
    const ID: rules::EventId;
    fn card(&self) -> terms::CardId;
    #[must_use]
    fn restrictions() -> Vec<rules::Restriction> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use crate::rules;
    use bevy::prelude::Entity;

    use crate::events;
    use crate::rules::traits::hook_event::HookEvent;

    #[test]
    fn test_usage() {
        let card = terms::CardId(Entity::PLACEHOLDER);
        let hook = events::OpeningHandAction { card };
        assert_eq!(
            events::OpeningHandAction::ID,
            rules::EventId("103.6/opening-hand-action")
        );
        assert_eq!(hook.card(), card);
        assert_eq!(events::OpeningHandAction::restrictions().len(), 1);
    }
}

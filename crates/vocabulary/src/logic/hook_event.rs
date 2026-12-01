use crate::terms;

/// An event a card can hook to ask a question or add a restriction.
pub trait HookEvent: Clone + Send + Sync + 'static {
    const ID: terms::EventId;
    fn card(&self) -> terms::CardId;
    #[must_use]
    fn restrictions() -> Vec<terms::Restriction> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use crate::logic::hook_event::HookEvent;
    use crate::terms;

    use bevy::prelude::Entity;

    use crate::events;

    #[test]
    fn test_usage() {
        let card = terms::CardId(Entity::PLACEHOLDER);
        let hook = events::OpeningHandAction { card };
        assert_eq!(
            events::OpeningHandAction::ID,
            terms::EventId("103.6/opening-hand-action")
        );
        assert_eq!(hook.card(), card);
        assert_eq!(events::OpeningHandAction::restrictions().len(), 1);
    }
}

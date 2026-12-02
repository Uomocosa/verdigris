use crate::terms;

/// An event a card can hook to ask a question or add a restriction.
pub trait HookEvent: Clone + Send + Sync + 'static {
    const ID: terms::EventId;
    fn card(&self) -> terms::CardId;
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::logic::hook_event::HookEvent;
    use crate::terms;

    use bevy::prelude::Entity;

    #[test]
    fn test_usage() {
        let card = terms::CardId(Entity::PLACEHOLDER);
        let hook = events::OpeningHandAction { card };
        assert_eq!(
            events::OpeningHandAction::ID,
            terms::EventId("103.6/opening-hand-action")
        );
        assert_eq!(hook.card(), card);
    }
}

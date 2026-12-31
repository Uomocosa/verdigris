use magic_vocabulary::logic::EventById;

pub fn by_id<E>(event: &E) -> EventById
where
    E: magic_vocabulary::logic::event::Event + magic_vocabulary::logic::EventArgs,
{
    EventById {
        id: E::ID,
        args: E::args().iter().filter_map(|id| event.arg(*id).map(|value| (*id, value))).collect(),
    }
}

#[cfg(test)]
mod tests {
    use crate::plugins::WasmRule;
    use magic_vocabulary::events;
    use magic_vocabulary::logic::EventById;
    use magic_vocabulary::logic::event::Event as _;

    use super::by_id;

    #[test]
    fn test_usage() {
        let loss = events::LoseLife::by(
            magic_vocabulary::terms::PlayerId(bevy::prelude::Entity::PLACEHOLDER),
            3,
        );
        let by_id = by_id(&loss);
        assert_eq!(by_id.id, events::LoseLife::ID);
        assert_eq!(by_id.amount(), Some(3));
        let _ = WasmRule::by_id(&loss);
        let _: Option<EventById> = None;
    }
}

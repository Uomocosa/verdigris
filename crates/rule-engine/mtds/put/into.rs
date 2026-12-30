use crate::sdk;

pub fn into(put: sdk::Put, zone: sdk::ZoneDest) -> sdk::Outcome {
    let sdk::Put(objects) = put;
    sdk::Outcome {
        actions: vec![sdk::Action::Put { objects, zone }],
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::players;
    use crate::sdk::prelude::GRAVEYARD;
    use crate::sdk::{Put, PutObjects};

    use super::into;

    #[test]
    fn test_usage() {
        let player = players::PlayerId(Entity::PLACEHOLDER);
        let outcome = into(
            Put(PutObjects::Cards(vec![Entity::PLACEHOLDER])),
            GRAVEYARD.of(player),
        );
        assert_eq!(outcome.actions.len(), 1);
    }
}

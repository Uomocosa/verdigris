use crate::logic;
use crate::terms;

pub fn into(put: logic::Put, zone: terms::Zone) -> logic::Outcome {
    let logic::Put(objects) = put;
    logic::Outcome {
        actions: vec![logic::Action::Put { objects, zone }],
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::GRAVEYARD;
    use crate::logic::{Put, PutObjects};
    use crate::terms;

    use super::into;

    #[test]
    fn test_usage() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let outcome = into(
            Put(PutObjects::Cards(vec![Entity::PLACEHOLDER])),
            GRAVEYARD.of(player),
        );
        assert_eq!(outcome.actions.len(), 1);
    }
}

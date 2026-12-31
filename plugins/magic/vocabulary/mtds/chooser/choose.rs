use crate::logic;

pub fn choose(chooser: logic::Chooser, count: u32, groups: &logic::Groups) -> logic::Question {
    logic::Question {
        id: chooser.id,
        count,
        groups: groups.groups.clone(),
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::logic::{Chooser, Groups};
    use crate::terms::{Card, ChoiceId, Name, PlayerId};

    use super::choose;

    #[test]
    fn test_usage() {
        let card = Card::new(
            Entity::from_bits(1),
            Name::default(),
            PlayerId(Entity::from_bits(2)),
            None,
        );
        let groups = Groups {
            groups: vec![vec![card]],
        };
        let question = choose(
            Chooser {
                id: ChoiceId("test/choice"),
            },
            1,
            &groups,
        );
        assert_eq!(question.id, ChoiceId("test/choice"));
        assert_eq!(question.count, 1);
        assert_eq!(question.groups, groups.groups);
    }
}

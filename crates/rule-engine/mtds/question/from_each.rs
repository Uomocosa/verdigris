use bevy::prelude::Entity;

use crate::sdk;

pub fn from_each(question: sdk::Question, groups: &[Vec<Entity>]) -> sdk::GroupsQuestion {
    sdk::GroupsQuestion {
        count: *question,
        groups: groups.to_vec(),
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::sdk::Question;

    use super::from_each;

    #[test]
    fn test_usage() {
        let groups = vec![vec![Entity::PLACEHOLDER], vec![]];
        let asked = from_each(Question::choose(1), &groups);
        assert_eq!(asked.count, 1);
        assert_eq!(asked.groups, groups);
    }
}

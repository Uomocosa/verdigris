use std::collections::HashSet;

use crate::effects;
use crate::rules;
use magic_vocabulary::terms;

pub fn keyword_restriction_ids() -> HashSet<rules::RestrictionId> {
    terms::ALL
        .iter()
        .flat_map(|build| build().abilities())
        .filter_map(|modification| {
            let effects::Modification::Rule(change) = modification else {
                return None;
            };
            let rules::Change::Restrict { restriction, .. } = change.change else {
                return None;
            };
            Some(restriction.id)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::keywords;
    use magic_vocabulary::keywords::{fear, horsemanship, intimidate};

    use super::keyword_restriction_ids;

    #[test]
    fn test_usage() {
        let ids = keyword_restriction_ids();
        assert!(ids.contains(&keywords::flying::BLOCKERS));
        assert!(ids.contains(&horsemanship::BLOCKERS));
        assert!(ids.contains(&fear::BLOCKERS));
        assert!(ids.contains(&intimidate::BLOCKERS));
        assert!(ids.contains(&keywords::defender::CANT_ATTACK));
        assert!(ids.contains(&keywords::hexproof::CANT_BE_TARGETED));
        assert!(ids.contains(&keywords::shroud::CANT_BE_TARGETED));
        assert!(ids.contains(&keywords::shadow::CANT_BE_BLOCKED_WITHOUT_SHADOW));
        assert!(ids.contains(&keywords::shadow::CANT_BLOCK_WITHOUT_SHADOW));
        assert!(ids.contains(&keywords::indestructible::CANT_BE_DESTROYED));
        assert!(
            ids.contains(&keywords::defender::CANT_ATTACK),
            "keyword ids carry the moved event restriction ids: {ids:?}"
        );
    }
}

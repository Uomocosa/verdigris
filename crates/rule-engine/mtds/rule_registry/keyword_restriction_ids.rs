use std::collections::HashSet;

use crate::effects;
use crate::rules;
use vocabulary::terms;

pub fn keyword_restriction_ids() -> HashSet<rules::RestrictionId> {
    terms::ALL
        .iter()
        .flat_map(|build| build().abilities())
        .filter_map(|modification| match modification {
            effects::Modification::Rule(change) => match change.change {
                rules::Change::Restrict { restriction, .. } => Some(restriction.id),
                _ => None,
            },
            effects::Modification::Characteristic(_)
            | effects::Modification::Continuous(_)
            | effects::Modification::Triggered(_)
            | effects::Modification::Activated(_)
            | effects::Modification::Spell(_)
            | effects::Modification::AnyTime(_)
            | effects::Modification::StateBased(_)
            | effects::Modification::TurnBased(_)
            | effects::Modification::TextChange(_)
            | effects::Modification::ModeCount(_)
            | effects::Modification::Targets(_)
            | effects::Modification::MayBeCommanderWith(_)
            | effects::Modification::MayPayBy { .. }
            | effects::Modification::CastBothHalves(_)
            | effects::Modification::Splice(_)
            | effects::Modification::RevealCompanion(_)
            | effects::Modification::SecretlyChosenNames(_)
            | effects::Modification::SectorChoice(_)
            | effects::Modification::Banding(_)
            | effects::Modification::SpecialAction(_)
            | effects::Modification::Cost(_) => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::keywords;
    use vocabulary::keywords::{fear, horsemanship, intimidate};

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

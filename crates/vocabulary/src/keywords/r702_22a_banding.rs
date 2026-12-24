use crate::prelude::*;

/// 702.22a
///
/// Banding is a static ability that modifies the rules for combat.
///
/// # Notes
///
/// The marker carries no rule change of its own: 702.22c–k are combat rules, performed by
/// `r702_22h_r702_22i_banding` (bands announced at 508.1e, composition refused there too) and read
/// by the declare-blockers and combat-damage rules. “Bands with other” (702.22b) and its damage
/// exceptions (702.22j/k second clause) are not covered — see the rule file's `# Notes`. No
/// test card needs them: grep for `bands with other` in `src/testing/cards/` finds none.
#[must_use]
pub fn banding() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities).redundant()
}

const ID: terms::KeywordId = terms::KeywordId("702.22/banding");

const fn abilities() -> Vec<terms::Modification> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::banding;

    #[test]
    fn banding_ability_matches_its_definition() {
        assert_eq!(banding().id, terms::KeywordId("702.22/banding"));
        assert_eq!(banding().abilities(), Vec::new());
    }
}

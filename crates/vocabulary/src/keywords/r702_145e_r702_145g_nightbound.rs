use crate::prelude::*;

/// 702.145e
///
/// Nightbound is found on the back faces of some double-faced cards and represents two
/// static abilities. “Nightbound” means “As it becomes day, if this permanent is back face up,
/// transform it” and “This permanent can’t transform except due to its nightbound ability.”
///
/// 702.145g Any time a player controls a permanent with nightbound, if it’s neither day nor
/// night and there are no permanents with daybound on the battlefield, it becomes night.
///
/// # See also
///
/// 702.145a Daybound and nightbound are found on opposite faces of some double-faced cards (see
/// rule 712, “Double-Faced Cards”).
///
/// # Notes
///
/// Nightbound is a marker keyword here: its presence is checked by `r702_145g_nightbound`,
/// which announces `BecomesNight` while the game has neither designation and no permanent has
/// daybound (702.145g). Not modelled yet: “As it becomes day, if this permanent is back face
/// up, transform it” (702.145e) and 702.145f (“Any time a player controls a permanent that is
/// back face up with nightbound and it’s day, that player transforms that permanent. This
/// happens immediately and isn’t a state-based action.”), and “This permanent can’t transform
/// except due to its nightbound ability” (702.145e) — transforming as it becomes day is the
/// next job.
#[must_use]
pub fn nightbound() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.145/nightbound");

const fn abilities() -> Vec<terms::Modification> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::nightbound;

    #[test]
    fn test_usage() {
        assert_eq!(nightbound().id, terms::KeywordId("702.145/nightbound"));
        assert_eq!(nightbound().abilities(), Vec::<terms::Modification>::new());
    }
}

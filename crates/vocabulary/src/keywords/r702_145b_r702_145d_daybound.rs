use crate::prelude::*;

/// 702.145b
///
/// Daybound is found on the front faces of some double-faced cards and represents three
/// static abilities. “Daybound” means “If it is night and this permanent is represented by a
/// double-faced card, it enters transformed,” “As it becomes night, if this permanent is front
/// face up, transform it,” and “This permanent can’t transform except due to its daybound
/// ability.” See rule 730, “Day and Night.”
///
/// 702.145d Any time a player controls a permanent with daybound, if it’s neither day nor night,
/// it becomes day.
///
/// # See also
///
/// 702.145a Daybound and nightbound are found on opposite faces of some double-faced cards (see
/// rule 712, “Double-Faced Cards”).
///
/// # Notes
///
/// Daybound is a marker keyword here: its presence is checked by `r702_145d_daybound`, which
/// announces `BecomesDay` while the game has neither designation (702.145d). Not modelled yet:
/// “If it is night and this permanent is represented by a double-faced card, it enters
/// transformed” (702.145b, entering transformed is a later job), “As it becomes night, if this
/// permanent is front face up, transform it” and 702.145c (“Any time a player controls a
/// permanent that is front face up with daybound and it’s night, that player transforms that
/// permanent. This happens immediately and isn’t a state-based action.”), and “This permanent
/// can’t transform except due to its daybound ability” (702.145b) — transforming as it becomes
/// night/day is the next job.
#[must_use]
pub fn daybound() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.145/daybound");

const fn abilities() -> Vec<terms::Modification> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::daybound;

    #[test]
    fn test_usage() {
        assert_eq!(daybound().id, terms::KeywordId("702.145/daybound"));
        assert_eq!(daybound().abilities(), Vec::<terms::Modification>::new());
    }
}

use crate::logic;
use crate::terms;

pub const fn may_be_commander_with(
    _: terms::This,
    quality: logic::Filter,
) -> logic::MayBeCommanderWith {
    logic::MayBeCommanderWith {
        quality,
        the_other_commander_must_match_too: false,
    }
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::card_text;

    use super::may_be_commander_with;

    #[test]
    fn test_usage() {
        assert_eq!(
            may_be_commander_with(THIS, card_text::creature()),
            THIS.may_be_commander_with(card_text::creature()),
            "702.124h–m: this may be designated a commander with a creature"
        );
        assert!(
            !may_be_commander_with(THIS, card_text::creature()).the_other_commander_must_match_too,
            "702.124k/m: by default nothing more is asked of the other commander"
        );
    }
}

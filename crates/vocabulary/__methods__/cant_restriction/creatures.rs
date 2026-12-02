use crate::card_text;
use crate::logic;

pub const fn creatures(restriction: logic::CantRestriction) -> logic::CantCreatureRestriction {
    logic::CantCreatureRestriction {
        restriction,
        filter: card_text::creatures(),
    }
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::keywords;
    use crate::logic;

    use super::creatures;

    #[test]
    fn test_usage() {
        let id = logic::RestrictionId::rule("test/cant-restriction-creatures");
        let restriction = logic::CantRestriction::from_roles::<events::DeclareBlocker>(
            events::DeclareBlocker::ATTACKER,
            events::DeclareBlocker::BLOCKER,
        );
        let built = creatures(restriction).without(keywords::shadow().id).per(id);
        let written =
            logic::EventRule::new::<events::DeclareBlocker>(events::DeclareBlocker::ATTACKER)
                .forbid(!events::DeclareBlocker::BLOCKER.has(keywords::shadow().id))
                .citing(id);
        assert_eq!(built, written);
    }
}

use crate::rules;
use magic_vocabulary::terms;

pub const fn with_pair(
    mut follow_up: rules::FollowUp,
    pair: Option<terms::LinkPair>,
) -> rules::FollowUp {
    follow_up.pair = pair;
    follow_up
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::logic::event::Event as _;
    use magic_vocabulary::terms;

    use super::with_pair;

    #[test]
    fn test_usage() {
        let (_, [p1, _]) = MockGame::new([P1, P2]);
        let follow_up = rules::FollowUp::new(*p1, p1.id, events::Draw::ID, Vec::new());
        let paired = with_pair(follow_up, Some(terms::LinkPair(0)));
        assert_eq!(paired.pair, Some(terms::LinkPair(0)));
        assert_eq!(paired.source, *p1);
    }
}

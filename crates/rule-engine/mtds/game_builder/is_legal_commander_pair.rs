use crate::cards;
use crate::testing;

pub fn is_legal_commander_pair(
    first: &cards::CardDefinition,
    second: &cards::CardDefinition,
) -> bool {
    let first_qualities = first.may_be_commander_with();
    let second_qualities = second.may_be_commander_with();
    let second_matches_first = first_qualities
        .iter()
        .any(|quality| testing::GameBuilder::condition_matches(quality, second));
    let first_matches_second = second_qualities
        .iter()
        .any(|quality| testing::GameBuilder::condition_matches(quality, first));
    (second_matches_first && (second_qualities.is_empty() || first_matches_second))
        || (first_matches_second && (first_qualities.is_empty() || second_matches_first))
}

#[cfg(test)]
mod tests {
    use crate::testing::*;

    use super::is_legal_commander_pair;

    #[test]
    fn test_usage() {
        let rograkh = (ROGRAKH_SON_OF_ROHGAHH.definition)();
        let ishai = (ISHAI_OJUTAI_DRAGONSLAYER.definition)();
        let bears = (GRIZZLY_BEARS.definition)();

        assert!(
            is_legal_commander_pair(&rograkh, &ishai),
            "702.124h: each has partner"
        );
        assert!(
            !is_legal_commander_pair(&rograkh, &bears),
            "702.124h: Grizzly Bears has no partner"
        );

        let erinis = (ERINIS_GLOOM_STALKER.definition)();
        let leader = (INSPIRING_LEADER.definition)();
        assert!(
            is_legal_commander_pair(&erinis, &leader),
            "702.124k: a legendary Background with a card that chooses a Background"
        );
        assert!(
            !is_legal_commander_pair(&leader, &bears),
            "702.124k: a Background without choose a Background"
        );
    }
}

use crate::cards;
use crate::testing;

pub fn is_legal_commander_pair(
    first: &cards::CardDefinition,
    second: &cards::CardDefinition,
) -> bool {
    let first_written = first.may_be_commander_with();
    let second_written = second.may_be_commander_with();
    first_written.iter().any(|wanted| {
        testing::GameBuilder::condition_matches(&wanted.quality, second)
            && (!wanted.the_other_commander_must_match_too
                || second_written
                    .iter()
                    .any(|back| testing::GameBuilder::condition_matches(&back.quality, first)))
    }) || second_written.iter().any(|wanted| {
        testing::GameBuilder::condition_matches(&wanted.quality, first)
            && (!wanted.the_other_commander_must_match_too
                || first_written
                    .iter()
                    .any(|back| testing::GameBuilder::condition_matches(&back.quality, second)))
    })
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

        let barbara = (BARBARA_WRIGHT.definition)();
        let doctor_with_partner = (TEST_DOCTOR_WITH_PARTNER.definition)();
        assert!(
            is_legal_commander_pair(&barbara, &doctor_with_partner),
            "702.124m: one of them is Doctor's companion; the Doctor's own partner \
             ability asks nothing more and is simply not the ability used"
        );

        let one_sided = (TEST_PARTNER_WITHOUT_RECIPROCAL.definition)();
        let thalia = (THALIA_GUARDIAN_OF_THRABEN.definition)();
        assert!(
            !is_legal_commander_pair(&one_sided, &thalia),
            "702.124i: each has a 'partner with [name]' ability with the other's \
             name — Thalia has none naming Test Partner Without Reciprocal back"
        );
    }
}

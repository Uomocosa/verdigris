use crate::prelude::*;

/// 702.169a
///
/// Solved is a keyword ability found on Case cards. See rule 719, “Case Cards.” “Solved” is
/// followed by ability text. Together, they represent a static ability, a triggered ability, or
/// an activated ability.
///
/// 702.169b For a static ability, “Solved — [Ability text]” means “As long as this Case is
/// solved, [ability text].”
///
/// 702.169c For a triggered ability, “Solved — [Ability text]” means “[Ability text]. This
/// ability triggers only if this Case is solved.”
///
/// 702.169d For an activated ability, “Solved — [Ability text]” means “[Ability text]. Activate
/// only if this Case is solved.”
///
/// # See also
///
/// 719.3a “To solve — [Condition]” means “At the beginning of your end step, if [condition] and
/// this Case is not solved, this Case becomes solved.”
///
/// 719.3b Solved is a designation a permanent can have. It has no rules meaning other than to
/// act as a marker that spells and abilities can identify. Once a permanent becomes solved, it
/// stays solved until it leaves the battlefield. The solved designation is neither an ability nor
/// part of the permanent’s copiable values.
///
/// 719.3c If a Case has the solved designation, “Solved — [Ability text]” is an ability that may
/// affect the game if it’s a static ability, it may trigger if it’s a triggered ability, and it
/// can be activated if it’s an activated ability. See rule 702.169, “Solved.”
///
/// # Notes
///
/// “Solved” grants its ability only while the source holds the `SOLVED` designation
/// (719.3b), the shape of 702.186b’s ∞: a continuous `Layered::GainAbilities` with
/// `as_long_as` `THIS.is(SOLVED)`, so the granted ability exists only while solved and ends
/// when the permanent leaves the battlefield (zone changes drop `Designations`). The granted
/// ability may be any category (702.169a) for the same reason. “To solve” is a triggered
/// ability at the beginning of its controller’s end step with an intervening “if” (603.4),
/// checked again on resolution (608.2a), whose effect becomes `SOLVED` through the
/// `BecomeDesignation` performer. 719.1’s illustration and 719.2’s frame have no rules
/// meaning and are not modelled.
#[must_use]
pub fn solved(ability: logic::Ability) -> logic::Keyword {
    logic::Keyword::from_params(ID, ability, |ability| abilities(ability.clone()))
}

const ID: terms::KeywordId = terms::KeywordId("702.169/solved");

fn abilities(ability: logic::Ability) -> Vec<terms::Modification> {
    modifications![
        terms::Continuous::new(
            &all(logic::Filter::source()),
            terms::Modification::Characteristic(terms::Layered::GainAbilities(vec![ability])),
        )
        .as_long_as(THIS.is(SOLVED))
    ]
}

/// 719.3a “To solve — [Condition]” means “At the beginning of your end step, if [condition] and
/// this Case is not solved, this Case becomes solved.”
#[must_use]
pub fn to_solve(condition: logic::Condition) -> logic::Keyword {
    logic::Keyword::from_params(TO_SOLVE_ID, condition, |condition| {
        to_solve_abilities(condition.clone())
    })
}

const TO_SOLVE_ID: terms::KeywordId = terms::KeywordId("719.3a/to-solve");

fn to_solve_abilities(condition: logic::Condition) -> Vec<terms::Modification> {
    modifications![at(
        beginning_of(END_STEP).of(YOU).if_(condition & !THIS.is(SOLVED)),
        |_| THIS.becomes(SOLVED)
    )]
}

#[cfg(test)]
mod tests {
    use crate::SOLVED;
    use crate::keywords::flying;
    use crate::logic;
    use crate::terms;

    use super::solved;
    use super::to_solve;

    #[test]
    fn test_usage() {
        let granted = logic::Ability::from(flying());
        let keyword = solved(granted.clone());
        assert_eq!(keyword.id, terms::KeywordId("702.169/solved"));
        let abilities = keyword.abilities();
        assert_eq!(abilities.len(), 1);
        let Some(terms::Modification::Continuous(continuous)) = abilities.first() else {
            panic!("solved is a continuous ability");
        };
        assert_eq!(
            continuous.modification,
            terms::Modification::Characteristic(terms::Layered::GainAbilities(vec![granted]))
        );
        assert_eq!(
            continuous.as_long_as,
            Some(logic::Condition::HasDesignation(SOLVED).of(crate::THIS))
        );

        let to_solve_keyword = to_solve(logic::Condition::True);
        assert_eq!(to_solve_keyword.id, terms::KeywordId("719.3a/to-solve"));
        assert_eq!(to_solve_keyword.abilities().len(), 1);
        let to_solve_abilities = to_solve_keyword.abilities();
        let Some(terms::Modification::Triggered(triggered)) = to_solve_abilities.first() else {
            panic!("to solve is a triggered ability");
        };
        assert_eq!(
            triggered.intervening_if,
            Some(
                logic::Condition::True
                    & !crate::logic::Condition::HasDesignation(SOLVED).of(crate::THIS)
            )
        );
    }
}

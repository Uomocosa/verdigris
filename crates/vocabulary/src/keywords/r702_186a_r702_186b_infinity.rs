use crate::prelude::*;

/// 702.186a ∞ (the mathematical symbol for infinity) is a keyword found on Infinity cards. “∞” is
/// followed by ability text. Together, they represent a static ability.
///
/// 702.186b “∞ — [Ability]” means “As long as this permanent is harnessed, it has [ability].” See
/// rule 701.64, “Harness.”
///
/// # Notes
///
/// The static ability is a continuous effect granting the printed ability
/// (`Layered::GainAbilities`, layer 6) with `as_long_as` the source is harnessed
/// (`THIS.is(HARNESSED)`, 701.64b's designation), so the granted ability exists only while the
/// designation holds and ends when the permanent leaves the battlefield (zone changes drop
/// `Designations`). The granted ability may be any category (702.186b's “[Ability]”): granted
/// keywords, triggered abilities (The Mind Stone's end-step trigger) and activated abilities
/// all enter through `GainAbilities`.
/// The harness action itself is `harness(..)` in `card_text::effects` (701.64a); the
/// `BecomeDesignation` performer (`r702_112b_becomes_designation`) inserts `HARNESSED`, skipping
/// objects that have left the battlefield, which is 701.64b's “Only permanents can be or become
/// harnessed.” Harnessed is not part of copiable values because a copy's characteristics come
/// from its definition, never from `Designations` (701.64b).
///
/// Not modelled: The Soul Stone's “Exile a creature you control” harness cost —
/// `ActivationCost` has no exile-another-permanent part today, so no fixture pays it; The Mind
/// Stone's {5}{W}, {T} harness cost is the modelled one.
#[must_use]
pub fn infinity(ability: logic::Ability) -> logic::Keyword {
    logic::Keyword::from_params(ID, ability, |ability| abilities(ability.clone()))
}

const ID: terms::KeywordId = terms::KeywordId("702.186/infinity");

fn abilities(ability: logic::Ability) -> Vec<terms::Modification> {
    modifications![
        terms::Continuous::new(
            &all(logic::Filter::source()),
            terms::Modification::Characteristic(terms::Layered::GainAbilities(vec![ability])),
        )
        .as_long_as(THIS.is(HARNESSED))
    ]
}

#[cfg(test)]
mod tests {
    use crate::HARNESSED;
    use crate::keywords::flying;
    use crate::logic;
    use crate::terms;

    use super::infinity;

    #[test]
    fn test_usage() {
        let granted = logic::Ability::from(flying());
        let keyword = infinity(granted.clone());
        assert_eq!(keyword.id, terms::KeywordId("702.186/infinity"));
        let abilities = keyword.abilities();
        assert_eq!(abilities.len(), 1);
        let Some(terms::Modification::Continuous(continuous)) = abilities.first() else {
            panic!("infinity is a continuous ability");
        };
        assert_eq!(
            continuous.modification,
            terms::Modification::Characteristic(terms::Layered::GainAbilities(vec![granted]))
        );
        assert_eq!(
            continuous.as_long_as,
            Some(logic::Condition::HasDesignation(HARNESSED).of(crate::THIS))
        );
    }
}

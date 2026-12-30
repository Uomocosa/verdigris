use crate::logic;
use crate::terms;

pub fn except(abilities: terms::Abilities, left_out: terms::KeywordId) -> terms::Abilities {
    let terms::Abilities(printed) = abilities;
    let kept = printed.into_iter().filter(|ability| {
        !matches!(
            ability,
            logic::Ability::Static(terms::StaticAbility::Keyword(named)) if named.id == left_out
        )
    });
    terms::Abilities(kept.collect())
}

// no test_usage necessary

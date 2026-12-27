use crate::logic;
use crate::terms;

pub fn except<Args>(
    abilities: terms::Abilities,
    keyword: impl logic::KeywordConstructor<Args>,
) -> terms::Abilities {
    let left_out = keyword.keyword_id();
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

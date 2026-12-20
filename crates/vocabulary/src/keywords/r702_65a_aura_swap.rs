use crate::prelude::*;

/// 702.65a Aura swap is an activated ability of some Aura cards. “Aura swap [cost]” means
/// “[Cost]: You may exchange this permanent with an Aura card in your hand.”
///
/// # See also
///
/// 702.65b If either half of the exchange can’t be completed, the ability has no effect.
#[must_use]
pub fn aura_swap(cost: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(ID, cost, |cost| abilities(*cost))
}

const ID: terms::KeywordId = terms::KeywordId("702.65a/aura-swap");

fn abilities(cost: logic::Cost) -> Vec<terms::Modification> {
    modifications![activated(
        cost,
        YOU.may(exchange(
            THIS,
            card() & subtype(AURA) & in_zone(HAND.of(YOU))
        ))
    )]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cost;
    use crate::terms;

    #[test]
    fn test_usage() {
        let keyword = aura_swap(cost![2, U]);
        assert_eq!(keyword.id, terms::KeywordId("702.65a/aura-swap"));
        assert_eq!(keyword.abilities().len(), 1);
    }
}

use crate::logic;
use crate::terms;

pub fn mana_cost(paid_with: terms::PaidWith) -> terms::CostAmount {
    terms::CostAmount {
        mana: logic::Mana::default(),
        per: None,
        paid_with: Some(terms::PaidWithAmount {
            paid_with,
            kind: terms::PaidWithKind::ManaCost,
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::mana_cost;

    #[test]
    fn test_usage() {
        let paid_with = terms::PaidWith {
            id: terms::KeywordId("702.48a/offering"),
            instance: 0,
        };
        assert_eq!(
            mana_cost(paid_with),
            terms::CostAmount {
                mana: crate::logic::Mana::default(),
                per: None,
                paid_with: Some(terms::PaidWithAmount {
                    paid_with,
                    kind: terms::PaidWithKind::ManaCost,
                }),
            }
        );
    }
}

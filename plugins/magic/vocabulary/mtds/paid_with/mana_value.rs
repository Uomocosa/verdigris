use crate::logic;
use crate::terms;

pub fn mana_value(paid_with: terms::PaidWith) -> terms::CostAmount {
    terms::CostAmount {
        mana: logic::Mana::default(),
        per: None,
        paid_with: Some(terms::PaidWithAmount {
            paid_with,
            kind: terms::PaidWithKind::ManaValue,
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::mana_value;

    #[test]
    fn test_usage() {
        let paid_with = terms::PaidWith {
            id: terms::KeywordId("702.119a/emerge"),
            instance: 0,
        };
        assert_eq!(
            mana_value(paid_with),
            terms::CostAmount {
                mana: crate::logic::Mana::default(),
                per: None,
                paid_with: Some(terms::PaidWithAmount {
                    paid_with,
                    kind: terms::PaidWithKind::ManaValue,
                }),
            }
        );
    }
}

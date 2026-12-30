use crate::logic;
use crate::terms;

pub fn power(paid_with: terms::PaidWith) -> terms::CostAmount {
    terms::CostAmount {
        mana: logic::Mana::default(),
        per: None,
        paid_with: Some(terms::PaidWithAmount {
            paid_with,
            kind: terms::PaidWithKind::Power,
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::power;

    #[test]
    fn test_usage() {
        let paid_with = terms::PaidWith {
            id: terms::KeywordId("702.180a/harmonize"),
            instance: 0,
        };
        assert_eq!(
            power(paid_with),
            terms::CostAmount {
                mana: crate::logic::Mana::default(),
                per: None,
                paid_with: Some(terms::PaidWithAmount {
                    paid_with,
                    kind: terms::PaidWithKind::Power,
                }),
            }
        );
    }
}

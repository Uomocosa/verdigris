use crate::terms;

pub fn lose_life(arg_id: terms::ArgId, amount: impl Into<terms::Amount>) -> terms::EventTemplate {
    terms::EventTemplate::LoseLife {
        who: arg_id.into(),
        amount: amount.into(),
    }
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::lose_life;

    #[test]
    fn test_usage() {
        let id = terms::ArgId("player");
        assert_eq!(
            lose_life(id, 2u32),
            terms::EventTemplate::LoseLife {
                who: id.into(),
                amount: terms::Amount::Fixed(2),
            }
        );
        assert_eq!(
            lose_life(id, id),
            terms::EventTemplate::LoseLife {
                who: id.into(),
                amount: terms::Amount::FromArg(id),
            }
        );
    }
}

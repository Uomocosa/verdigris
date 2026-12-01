use crate::terms;

pub fn of(
    quantity: terms::PlayerQuantity,
    player: impl Into<terms::Subject>,
) -> terms::PlayerQuantityOf {
    terms::PlayerQuantityOf {
        quantity,
        player: player.into(),
    }
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use crate::YOU;

    use super::of;

    #[test]
    fn test_usage() {
        assert_eq!(
            of(terms::PlayerQuantity::Life, YOU),
            terms::PlayerQuantityOf {
                quantity: terms::PlayerQuantity::Life,
                player: YOU.into(),
            }
        );
    }
}

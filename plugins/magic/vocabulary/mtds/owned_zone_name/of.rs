use crate::terms;

pub fn of(name: terms::OwnedZoneName, player: impl Into<terms::Subject>) -> terms::Zone {
    terms::Zone::Owned {
        name,
        of: player.into(),
    }
}

#[cfg(test)]
mod tests {
    use crate::terms;
    use crate::terms::arg_ref::OWNER;

    use super::of;

    #[test]
    fn test_usage() {
        let hand = terms::OwnedZoneName::new(terms::ZoneName::Hand);
        assert_eq!(
            of(hand, OWNER),
            terms::Zone::Owned {
                name: hand,
                of: OWNER.into(),
            }
        );
    }
}

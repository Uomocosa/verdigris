use crate::logic;
use crate::terms;

pub fn of(zone_ref: terms::ZoneRef, player: impl Into<logic::Players>) -> terms::ZoneRef {
    terms::ZoneRef {
        zone: zone_ref.zone,
        of: player.into(),
    }
}

#[cfg(test)]
mod tests {
    use crate::logic;

    use crate::terms;

    use crate::HAND;
    use crate::YOU;

    use super::of;

    #[test]
    fn test_usage() {
        let hand = terms::ZoneRef {
            zone: HAND,
            of: logic::Players::All,
        };
        assert_eq!(
            of(hand, YOU),
            terms::ZoneRef {
                zone: HAND,
                of: logic::Players::You,
            }
        );
    }
}

use crate::rules;
use crate::terms;

pub fn of(zone_ref: terms::ZoneRef, player: impl Into<rules::Players>) -> terms::ZoneRef {
    terms::ZoneRef {
        zone: zone_ref.zone,
        of: player.into(),
    }
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use crate::HAND;
    use crate::YOU;
    use crate::rules;

    use super::of;

    #[test]
    fn test_usage() {
        let hand = terms::ZoneRef {
            zone: HAND,
            of: rules::Players::All,
        };
        assert_eq!(
            of(hand, YOU),
            terms::ZoneRef {
                zone: HAND,
                of: rules::Players::You,
            }
        );
    }
}

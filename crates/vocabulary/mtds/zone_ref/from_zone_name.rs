use crate::logic;
use crate::terms;

pub const fn from_zone_name(zone: terms::ZoneName) -> terms::ZoneRef {
    terms::ZoneRef {
        zone,
        of: logic::Players::All,
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::logic;

    use crate::terms;

    use super::from_zone_name;

    #[test]
    fn test_usage() {
        assert_eq!(
            from_zone_name(HAND),
            terms::ZoneRef {
                zone: HAND,
                of: logic::Players::All,
            }
        );
        assert_eq!(
            terms::ZoneRef::from(BATTLEFIELD),
            terms::ZoneRef {
                zone: BATTLEFIELD,
                of: logic::Players::All,
            }
        );
    }
}

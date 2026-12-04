use crate::logic;
use crate::terms;

pub const fn from_zone(zone: terms::Zone) -> terms::ZoneRef {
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

    use super::from_zone;

    #[test]
    fn test_usage() {
        assert_eq!(
            from_zone(HAND),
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

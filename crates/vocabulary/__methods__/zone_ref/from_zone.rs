use crate::rules;
use crate::terms;

pub const fn from_zone(zone: terms::Zone) -> terms::ZoneRef {
    terms::ZoneRef {
        zone,
        of: rules::Players::All,
    }
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use crate::rules;
    use crate::{BATTLEFIELD, HAND};

    use super::from_zone;

    #[test]
    fn test_usage() {
        assert_eq!(
            from_zone(HAND),
            terms::ZoneRef {
                zone: HAND,
                of: rules::Players::All,
            }
        );
        assert_eq!(
            terms::ZoneRef::from(BATTLEFIELD),
            terms::ZoneRef {
                zone: BATTLEFIELD,
                of: rules::Players::All,
            }
        );
    }
}

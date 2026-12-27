use crate::logic;
use crate::terms;

pub fn may_be_cast_from(_: terms::This, zone: impl Into<terms::ZoneName>) -> logic::MayCastFrom {
    logic::MayCastFrom {
        zone: Some(terms::OwnedZoneName::new(zone.into())),
        when: None,
        form: terms::CastFormKind::Alternative,
        listed: None,
    }
}

#[cfg(test)]
mod tests {
    use crate::EXILE;
    use crate::GRAVEYARD;
    use crate::THIS;
    use crate::terms;

    use super::may_be_cast_from;

    #[test]
    fn test_usage() {
        assert_eq!(
            may_be_cast_from(THIS, GRAVEYARD).zone,
            Some(terms::OwnedZoneName::new(terms::ZoneName::Graveyard))
        );
        assert_eq!(
            may_be_cast_from(THIS, EXILE).zone,
            Some(terms::OwnedZoneName::new(terms::ZoneName::Exile))
        );
    }
}

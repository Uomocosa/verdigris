use crate::logic;
use crate::terms;

pub const fn may_be_cast(_: terms::This) -> logic::MayCastFrom {
    logic::MayCastFrom {
        zone: None,
        when: None,
        form: terms::CastFormKind::Alternative,
        listed: None,
    }
}

#[cfg(test)]
mod tests {
    use crate::THIS;

    use super::may_be_cast;

    #[test]
    fn test_usage() {
        let permission = may_be_cast(THIS);
        assert_eq!(permission.zone, None, "702.162a: no zone is named");
        assert_eq!(permission.build(), None, "no waiver is built");
    }
}

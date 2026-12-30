use crate::logic;
use crate::terms;

pub const fn may_be_cast_as(
    _: terms::This,
    listed: terms::FaceDownCharacteristics,
) -> logic::MayCastFrom {
    logic::MayCastFrom {
        zone: None,
        when: None,
        form: terms::CastFormKind::FaceDown,
        listed: Some(listed),
    }
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::terms;

    use super::may_be_cast_as;

    #[test]
    fn test_usage() {
        let permission = may_be_cast_as(THIS, terms::FACE_DOWN_2_2);
        assert_eq!(
            permission.zone, None,
            "702.37c: no zone permission is given"
        );
        assert_eq!(permission.form, terms::CastFormKind::FaceDown);
        assert_eq!(
            permission.listed,
            Some(terms::FACE_DOWN_2_2),
            "702.37a: cast as a 2/2 face-down creature"
        );
        assert_eq!(permission.build(), None, "no waiver is built");
    }
}

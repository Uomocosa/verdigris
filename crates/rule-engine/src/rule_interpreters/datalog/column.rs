use crate::datalog;
use crate::rules;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Column {
    pub arg: rules::ArgRef,
    pub kind: datalog::ColumnKind,
}

impl Column {
    #[must_use]
    #[rustfmt::skip]
    pub const fn object(arg: rules::ArgRef) -> Self { Self { arg, kind: datalog::ColumnKind::Object } }
    #[must_use]
    #[rustfmt::skip]
    pub const fn player(arg: rules::ArgRef) -> Self { Self { arg, kind: datalog::ColumnKind::Player } }
    #[must_use]
    #[rustfmt::skip]
    pub const fn object_or_player(arg: rules::ArgRef) -> Self { Self { arg, kind: datalog::ColumnKind::ObjectOrPlayer } }
    #[must_use]
    #[rustfmt::skip]
    pub const fn zone(arg: rules::ArgRef) -> Self { Self { arg, kind: datalog::ColumnKind::Zone } }
    #[must_use]
    #[rustfmt::skip]
    pub const fn ability_of(arg: rules::ArgRef) -> Self { Self { arg, kind: datalog::ColumnKind::AbilityOf } }
}

#[cfg(test)]
mod tests {
    use crate::datalog;
    use crate::events;
    use crate::rules;

    use super::Column;

    #[test]
    fn test_usage() {
        let object = Column::object(rules::ArgRef::Arg(events::Play::CARD));
        assert_eq!(object.arg, rules::ArgRef::Arg(events::Play::CARD));
        assert_eq!(object.kind, datalog::ColumnKind::Object);
        let player = Column::player(rules::ArgRef::Arg(events::Play::PLAYER));
        assert_eq!(player.kind, datalog::ColumnKind::Player);
        let object_or_player =
            Column::object_or_player(rules::ArgRef::Arg(events::BecomeTarget::TARGET));
        assert_eq!(object_or_player.kind, datalog::ColumnKind::ObjectOrPlayer);
        let zone = Column::zone(rules::ArgRef::Arg(events::MoveToZone::TO));
        assert_eq!(zone.kind, datalog::ColumnKind::Zone);
        let ability = Column::ability_of(rules::ArgRef::Arg(events::Activate::ABILITY));
        assert_eq!(ability.kind, datalog::ColumnKind::AbilityOf);
        assert_eq!(ability.arg, rules::ArgRef::Arg(events::Activate::ABILITY));
    }
}

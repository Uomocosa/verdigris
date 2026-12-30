use crate::terms;

/// The zone a spell is cast from, or is not cast from (601.2a: a spell is usually cast
/// from the hand, but may be cast from elsewhere).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum OriginZone {
    In(terms::ZoneName),
    NotIn(terms::ZoneName),
}

#[rustfmt::skip]
impl From<terms::ZoneName> for OriginZone {
    fn from(zone: terms::ZoneName) -> Self { Self::In(zone) }
}

#[rustfmt::skip]
impl From<terms::OwnedZoneName> for OriginZone {
    fn from(zone: terms::OwnedZoneName) -> Self { Self::In(*zone) }
}

#[rustfmt::skip]
impl std::ops::Not for terms::OwnedZoneName {
    type Output = OriginZone;

    fn not(self) -> Self::Output { OriginZone::NotIn(*self) }
}

use derive_more::Deref;

use crate::logic;
use crate::terms;

/// 702.112b
///
/// Renowned is a designation that has no rules meaning other than to act as a marker that
/// the renown ability and other spells and abilities can identify. Only permanents can be or become
/// renowned. Once a permanent becomes renowned, it stays renowned until it leaves the battlefield.
/// Renowned is neither an ability nor part of the permanent’s copiable values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Deref, serde::Serialize)]
pub struct Designation(pub &'static str);

impl<'de> serde::Deserialize<'de> for Designation {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        Ok(Self(terms::deserialize_name::deserialize_name(
            deserializer,
        )?))
    }
}

impl logic::Gets for Designation {
    type Output = logic::Lasting;

    #[rustfmt::skip]
    fn kind(self) -> terms::EffectKind { terms::EffectKind::BecomeDesignation(self) }

    fn build(mut effect: logic::Effect) -> Self::Output {
        if let Some(terms::Subject::One(reference)) = effect.affected {
            effect.object = Some(reference);
            effect.affected = None;
        }
        logic::Lasting::from(effect)
    }
}

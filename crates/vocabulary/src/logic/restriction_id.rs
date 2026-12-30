use crate::datalog;
use crate::logic;
use crate::terms;
use std::fmt::Display;

use atomic_delegate_macros::atomic_delegates;

/// Identifies a restriction by card, kind and event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
pub struct RestrictionId {
    pub card: &'static str,
    pub kind: &'static str,
    pub event: terms::EventId,
}

impl<'de> serde::Deserialize<'de> for RestrictionId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(serde::Deserialize)]
        struct Raw {
            card: String,
            kind: String,
            event: terms::EventId,
        }
        let raw = Raw::deserialize(deserializer)?;
        Ok(Self {
            card: datalog::Symbols::deserialize_name(raw.card).map_err(serde::de::Error::custom)?,
            kind: datalog::Symbols::deserialize_name(raw.kind).map_err(serde::de::Error::custom)?,
            event: raw.event,
        })
    }
}

impl RestrictionId {
    pub const UNSET: &'static str = "";
}

#[atomic_delegates]
impl RestrictionId {
    #[must_use]
    pub const fn rule(id: &'static str) -> Self {}
}

impl From<RestrictionId> for frogmyr::Value {
    fn from(id: RestrictionId) -> Self {
        Self::Sym(id.card)
    }
}

impl Display for RestrictionId {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.kind.is_empty() {
            write!(formatter, "{}", self.card)
        } else {
            write!(formatter, "{}/{}/{}", self.card, self.kind, *self.event)
        }
    }
}

#[atomic_delegates]
impl RestrictionId {
    #[must_use]
    pub fn restriction(self, condition: logic::Condition) -> terms::Restriction {}
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic::event::Event;

    use crate::terms;

    use crate::events;

    use super::RestrictionId;

    #[test]
    fn test_usage() {
        let id = RestrictionId::rule("509.1a/untapped");
        let built = id.restriction(!card_text::has::<terms::Tapped>());
        assert_eq!(built.id, RestrictionId::rule("509.1a/untapped"));
        assert_eq!(built.condition, !card_text::has::<terms::Tapped>());
        assert_eq!(id.to_string(), "509.1a/untapped");
        assert_eq!(
            frogmyr::Value::from(id),
            frogmyr::Value::Sym("509.1a/untapped")
        );
    }

    #[test]
    fn card_restriction_displays_card_kind_and_event() {
        let id = RestrictionId {
            card: "test_safe_haven",
            kind: "cant",
            event: events::Destroy::ID,
        };
        assert_eq!(id.to_string(), "test_safe_haven/cant/701.8a/destroy");
    }
}

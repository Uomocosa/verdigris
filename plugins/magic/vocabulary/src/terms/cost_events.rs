use crate::events;
use crate::logic::event::Event;
use crate::terms;

/// The events a cost increase or reduction applies to: casting a spell, or activating an
/// ability (601.2f, 602.2b).
///
/// `|` is the union of both events ("to cast or activate"), never `&`: in this syntax
/// `&` restricts (a filter conjunction) and does not add events.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum CostEvents {
    Cast,
    Activate,
    CastAndActivate,
}

impl CostEvents {
    #[must_use]
    pub fn covers(self, id: terms::EventId) -> bool {
        match self {
            Self::Cast => id == events::Cast::ID,
            Self::Activate => id == events::Activate::ID,
            Self::CastAndActivate => id == events::Cast::ID || id == events::Activate::ID,
        }
    }

    #[must_use]
    pub fn targets(self) -> Vec<terms::Target> {
        match self {
            Self::Cast => vec![terms::Target::event::<events::Cast>()],
            Self::Activate => vec![terms::Target::event::<events::Activate>()],
            Self::CastAndActivate => vec![
                terms::Target::event::<events::Cast>(),
                terms::Target::event::<events::Activate>(),
            ],
        }
    }
}

impl std::ops::BitAnd for CostEvents {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        match (self, rhs) {
            (Self::Cast, Self::Activate)
            | (Self::Activate, Self::Cast)
            | (Self::CastAndActivate, _)
            | (_, Self::CastAndActivate) => Self::CastAndActivate,
            (Self::Cast, Self::Cast) => Self::Cast,
            (Self::Activate, Self::Activate) => Self::Activate,
        }
    }
}

impl std::ops::BitOr for CostEvents {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        match (self, rhs) {
            (Self::Cast, Self::Cast) => Self::Cast,
            (Self::Activate, Self::Activate) => Self::Activate,
            _ => Self::CastAndActivate,
        }
    }
}

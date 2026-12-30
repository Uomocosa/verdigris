use crate::terms;

/// A zone as card text names it: a player's library, hand, or graveyard; the battlefield under a
/// player's control; or a zone shared by all players (400.1, 110.2a).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Zone {
    Owned {
        name: terms::OwnedZoneName,
        of: terms::Subject,
    },
    Battlefield {
        name: terms::BattlefieldName,
        under: terms::ArgRef,
    },
    Exile,
    Stack,
}

impl Zone {
    /// “Exile of [player]” (702.170d: “cast it from exile” by its owner): the shared exile
    /// zone asked about for one player (the owned-zone shape `OwnedZoneName::of` gives a
    /// player’s own zones). Only the shared zones take a player; an owned zone or the
    /// battlefield already names whose it is.
    #[must_use]
    pub fn of(self, player: impl Into<terms::Subject>) -> Self {
        match self {
            Self::Exile => Self::Owned {
                name: terms::OwnedZoneName::new(terms::ZoneName::Exile),
                of: player.into(),
            },
            Self::Stack => Self::Owned {
                name: terms::OwnedZoneName::new(terms::ZoneName::Stack),
                of: player.into(),
            },
            owned_or_battlefield => owned_or_battlefield,
        }
    }
}

impl From<Zone> for terms::ZoneName {
    fn from(zone: Zone) -> Self {
        match zone {
            Zone::Owned { name, .. } => *name,
            Zone::Battlefield { name, .. } => *name,
            Zone::Exile => Self::Exile,
            Zone::Stack => Self::Stack,
        }
    }
}

// no test_usage necessary

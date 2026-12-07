use crate::terms;

/// A zone as card text names it: a player's library, hand, or graveyard; the battlefield under a
/// player's control; or a zone shared by all players (400.1, 110.2a).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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

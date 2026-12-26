use crate::logic;
use crate::terms;

#[must_use]
pub const fn exile_from_top_of(zone: terms::OwnedZoneName) -> ExileFromTopZone {
    ExileFromTopZone { zone }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ExileFromTopZone {
    zone: terms::OwnedZoneName,
}

impl ExileFromTopZone {
    #[must_use]
    pub const fn until(self, until: logic::Filter) -> ExileFromTopEffect {
        ExileFromTopEffect {
            zone: self.zone,
            until,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ExileFromTopEffect {
    zone: terms::OwnedZoneName,
    until: logic::Filter,
}

impl ExileFromTopEffect {
    #[must_use]
    pub fn then(
        self,
        follow_up: impl FnOnce(logic::ExiledFromTop) -> logic::Effect,
    ) -> logic::Effect {
        logic::Effect {
            kind: terms::EffectKind::ExileFromTop {
                zone: self.zone,
                until: self.until,
                then: Some(Box::new(follow_up(logic::ExiledFromTop))),
            },
            follow_ups: [None, None, None, None],
            then: None,
            duration: terms::Duration::Instant,
            target: None,
            affected: None,
            may: None,
            object: None,
        }
    }
}

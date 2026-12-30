use crate::logic;
use crate::terms;

#[must_use]
pub fn search(zone: impl Into<terms::Zone>) -> SearchZone {
    SearchZone {
        zone: zone.into(),
        affected: None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SearchZone {
    pub(crate) zone: terms::Zone,
    pub(crate) affected: Option<terms::Subject>,
}

impl SearchZone {
    #[must_use]
    pub(crate) fn by(self, subject: impl Into<terms::Subject>) -> Self {
        Self {
            affected: Some(subject.into()),
            ..self
        }
    }

    #[must_use]
    pub fn for_(self, selection: terms::Selection) -> SearchEffect {
        SearchEffect {
            count: selection.count,
            zone: self.zone,
            filter: selection.filter,
            affected: self.affected,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SearchEffect {
    pub count: terms::Amount,
    pub zone: terms::Zone,
    pub filter: logic::Filter,
    pub(crate) affected: Option<terms::Subject>,
}

impl SearchEffect {
    #[must_use]
    pub fn then<R: Into<logic::Effect>>(
        self,
        follow_up: impl FnOnce(logic::Found) -> R,
    ) -> logic::Effect {
        logic::Effect {
            kind: terms::EffectKind::Search {
                count: self.count,
                zone: self.zone,
                filter: self.filter,
                then: Some(Box::new(follow_up(logic::Found).into())),
            },
            follow_ups: [None, None, None, None],
            then: None,
            duration: terms::Duration::Instant,
            target: None,
            affected: self.affected,
            may: None,
            object: None,
        }
    }
}

use crate::events;
use crate::logic;
use crate::terms;

/// 614.12a: one entering replacement the permanent's controller may accept or decline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OptionalEntering {
    /// The replacement applied when the controller accepts.
    pub replacement: terms::Replacement,
    /// The follow-up when the controller declines: “If you don’t, it gains haste.” (CR 702.136a)
    pub otherwise: Option<logic::Effect>,
}

impl OptionalEntering {
    /// 702.136a: "If you don't, it gains haste." The handle names the new object in the
    /// destination zone (400.7j), which only exists after the move.
    #[must_use]
    pub fn otherwise<F, R>(mut self, effect: F) -> Self
    where
        F: FnOnce(events::MoveToZoneRoles) -> R,
        R: Into<logic::Effect>,
    {
        self.otherwise = Some(effect(events::MoveToZoneRoles).into());
        self
    }
}

impl From<OptionalEntering> for terms::Modification {
    fn from(optional: OptionalEntering) -> Self {
        terms::Replacement::from(optional).into()
    }
}

impl From<OptionalEntering> for terms::Replacement {
    fn from(optional: OptionalEntering) -> Self {
        let Self::Rule(mut change) = optional.replacement;
        if let terms::Change::Modify { modification, .. } = &mut change.change {
            *modification = terms::EnteringModification::Optional {
                modification: Box::new(modification.clone()),
                otherwise: optional.otherwise.map(Box::new),
            };
        }
        Self::Rule(change)
    }
}

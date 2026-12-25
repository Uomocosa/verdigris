use crate::logic;
use crate::terms;

/// A `put(x).from(ZONE).into(ZONE)` effect under construction (400.3, 400.6, 400.7).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PutEffect {
    pub object: logic::PutObject,
    pub from: Option<terms::ZoneName>,
    pub tapped: bool,
    pub enters_face: Option<terms::Face>,
}

impl PutEffect {
    /// If the object isn't in this zone when the effect resolves, it does nothing.
    #[must_use]
    pub fn from(mut self, zone: impl Into<terms::ZoneName>) -> Self {
        self.from = Some(zone.into());
        self
    }

    /// 614.1c: “put onto the battlefield tapped” (702.49a). The object enters tapped.
    #[must_use]
    pub const fn tapped(mut self) -> Self {
        self.tapped = true;
        self
    }

    /// 712.14a: “Return this card to the battlefield transformed” (702.167a). The object
    /// enters with its back face up.
    #[must_use]
    pub const fn transformed(mut self) -> Self {
        self.enters_face = Some(terms::Face::Back);
        self
    }

    /// Hideaway’s rest goes “on the bottom of your library in a random order” (702.75a): the
    /// library of the ability's controller. A library takes new cards at its bottom (401.4);
    /// `.in_random_order()` on the result asks the put to shuffle them first (701.24a).
    #[must_use]
    pub fn on_bottom_of(self, library: terms::OwnedZoneName) -> logic::Effect {
        match self.object {
            logic::PutObject::Arg(objects) => {
                logic::Effect::from_kind(terms::EffectKind::PutObjects {
                    objects,
                    zone: library.of(terms::arg_ref::YOU),
                    random_order: false,
                })
            }
            logic::PutObject::Target(_) => self.into(library.of(terms::arg_ref::YOU)),
        }
    }

    /// 400.3. If an object would go to any library, graveyard, or hand other than its owner’s,
    /// it goes to its owner’s corresponding zone.
    ///
    /// ```
    /// use vocabulary::{card_text, creature, terms, ANY, GRAVEYARD};
    ///
    /// let effect = card_text::put(card_text::target(1, creature())).into(GRAVEYARD.of(ANY));
    /// assert!(matches!(effect.kind, terms::EffectKind::PutIntoZone { .. }));
    /// ```
    ///
    /// A bare owned-zone name is not a complete zone:
    ///
    /// ```compile_fail
    /// use vocabulary::{card_text, creature, HAND};
    ///
    /// let _ = card_text::put(card_text::target(1, creature())).into(HAND);
    /// ```
    #[must_use]
    pub fn into(self, zone: terms::Zone) -> logic::Effect {
        let (target, object) = match self.object {
            logic::PutObject::Target(found) => (Some(found), None),
            logic::PutObject::Arg(reference) => (None, Some(reference)),
        };
        logic::Effect {
            kind: terms::EffectKind::PutIntoZone {
                zone,
                counters: Vec::new(),
                from: self.from,
                tapped: self.tapped,
                enters_face: self.enters_face,
            },
            follow_ups: [None, None, None, None],
            then: None,
            duration: terms::Duration::Instant,
            target,
            affected: None,
            may: None,
            object,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::card_text;
    use crate::creature;
    use crate::logic;
    use crate::terms;
    use crate::terms::arg_ref::OWNER;

    use super::PutEffect;

    #[test]
    fn test_usage() {
        let effect = PutEffect {
            object: logic::PutObject::Target(card_text::target(1, creature())),
            from: None,
            tapped: false,
            enters_face: None,
        }
        .into(HAND.of(OWNER));
        assert_eq!(
            effect.kind,
            terms::EffectKind::PutIntoZone {
                zone: HAND.of(OWNER),
                counters: Vec::new(),
                from: None,
                tapped: false,
                enters_face: None,
            }
        );
        assert_eq!(effect.target, Some(card_text::target(1, creature())));
        assert_eq!(effect.object, None);
        let from_role = PutEffect {
            object: logic::PutObject::Arg(terms::ArgRef::TriggerArg(terms::ArgId(
                "603.6c/leave-the-battlefield/new-object",
            ))),
            from: None,
            tapped: false,
            enters_face: None,
        }
        .into(HAND.of(OWNER));
        assert!(from_role.target.is_none());
        assert!(from_role.object.is_some());
        let from_zone = PutEffect {
            object: logic::PutObject::Target(card_text::target(1, creature())),
            from: None,
            tapped: false,
            enters_face: None,
        }
        .from(GRAVEYARD)
        .into(HAND.of(OWNER));
        assert!(matches!(
            from_zone.kind,
            terms::EffectKind::PutIntoZone { from: Some(_), .. }
        ));
        let tapped = PutEffect {
            object: logic::PutObject::Target(card_text::target(1, creature())),
            from: None,
            tapped: false,
            enters_face: None,
        }
        .tapped()
        .into(HAND.of(OWNER));
        assert!(matches!(
            tapped.kind,
            terms::EffectKind::PutIntoZone { tapped: true, .. }
        ));
    }
}

use crate::HAND;
use crate::card_text;
use crate::logic;
use crate::terms;

/// A `put(x).from(ZONE).into(ZONE)` effect under construction (400.3, 400.6, 400.7).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PutEffect {
    pub object: logic::PutObject,
    pub from: Option<terms::ZoneName>,
    pub tapped: bool,
    pub enters_face: Option<terms::Face>,
    pub attacking: Option<terms::ArgRef>,
    /// 401.4: “on top of” or “on the bottom of” a library, set by `on_top_of`/`on_bottom_of`.
    pub library_position: Option<terms::LibraryPosition>,
}

#[rustfmt::skip]
impl PutEffect {
    /// Hideaway’s rest goes “on the bottom of your library in a random order” (702.75a): the
    /// library of the ability's controller. A library takes new cards at its bottom (401.4);
    /// `.in_random_order()` on the result asks the put to shuffle them first (701.24a).
    #[must_use]
    pub fn on_bottom_of(self, library: terms::Library) -> logic::Effect { self.in_library(library, terms::LibraryPosition::Bottom) }

    /// Time Ebb: “Put target creature on top of its owner's library.” 401.4: the cards are
    /// put in a specific position in the library, here the top.
    #[must_use]
    pub fn on_top_of(self, library: terms::Library) -> logic::Effect { self.in_library(library, terms::LibraryPosition::Top) }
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

    /// 508.4: “put … tapped and attacking [that player]” (702.49a): the object enters
    /// attacking that player, without being declared as an attacker.
    #[must_use]
    pub fn attacking(mut self, player: impl Into<terms::ArgRef>) -> Self {
        self.attacking = Some(player.into());
        self
    }

    /// 712.14a: “Return this card to the battlefield transformed” (702.167a). The object
    /// enters with its back face up.
    #[must_use]
    pub const fn transformed(mut self) -> Self {
        self.enters_face = Some(terms::Face::Back);
        self
    }

    fn in_library(
        mut self,
        library: terms::Library,
        position: terms::LibraryPosition,
    ) -> logic::Effect {
        let zone: terms::Zone = library.into();
        self.library_position = Some(position);
        match self.object {
            logic::PutObject::Arg(objects) => {
                logic::Effect::from_kind(terms::EffectKind::PutObjects {
                    objects,
                    zone,
                    random_order: false,
                    position,
                })
            }
            logic::PutObject::Target(_) => self.into_effect(zone),
            logic::PutObject::Selection(selection) => selection_in_library(
                selection,
                self.from,
                self.tapped,
                self.enters_face,
                library,
                position,
            ),
        }
    }

    /// 400.3. If an object would go to any library, graveyard, or hand other than its owner’s,
    /// it goes to its owner’s corresponding zone.
    ///
    /// ```
    /// use magic_vocabulary::{card_text, creature, terms, ANY, GRAVEYARD};
    ///
    /// let effect = card_text::put(card_text::target(1, creature())).into(GRAVEYARD.of(ANY));
    /// assert!(matches!(effect.kind, terms::EffectKind::PutIntoZone { .. }));
    /// ```
    ///
    /// A bare owned-zone name is not a complete zone:
    ///
    /// ```compile_fail
    /// use magic_vocabulary::{card_text, creature, HAND};
    ///
    /// let _ = card_text::put(card_text::target(1, creature())).into(HAND);
    /// ```
    ///
    /// A library is not a plain zone either, so a put into a library must say where in it
    /// the card goes, with `on_top_of` or `on_bottom_of`:
    ///
    /// ```compile_fail
    /// use magic_vocabulary::{card_text, creature, LIBRARY, terms::arg_ref::OWNER};
    ///
    /// let _ = card_text::put(card_text::target(1, creature())).into(LIBRARY.of(OWNER));
    /// ```
    /// “Return [object] to its owner’s hand” (702.49a, 702.109a, 702.188a) is this put
    /// into the owner’s hand (400.6; “return” is not a CR term): as an effect it moves the
    /// object, as a cost (118.1) it is a `ReturnToHand` part. The position decides, like
    /// `exile(..)` and `sacrifice(..)`. A put into any other zone, of a target or named
    /// object, or stating `.from(..)` has no cost form: as a cost it is
    /// `Cost::not_a_cost()`.
    #[must_use]
    pub fn into(self, zone: terms::Zone) -> logic::CostOrEffect {
        let cost = if self.from.is_some() {
            None
        } else {
            return_to_hand_cost(&self.object, zone)
        };
        let effect = self.into_effect(zone);
        match cost {
            Some(cost) => logic::CostOrEffect::new(effect, cost),
            None => logic::CostOrEffect::effect_only(effect),
        }
    }

    fn into_effect(self, zone: terms::Zone) -> logic::Effect {
        if let logic::PutObject::Selection(selection) = &self.object {
            let from = self.from;
            let tapped = self.tapped;
            let enters_face = self.enters_face;
            let attacking = self.attacking;
            let library_position = self.library_position;
            return card_text::choose(selection.count.clone(), selection.filter.clone()).then(
                |chosen| {
                    Self {
                        object: logic::PutObject::Arg(chosen.object()),
                        from,
                        tapped,
                        enters_face,
                        attacking,
                        library_position,
                    }
                    .into_effect_inner(zone)
                },
            );
        }
        self.into_effect_inner(zone)
    }

    fn into_effect_inner(self, zone: terms::Zone) -> logic::Effect {
        let (target, object) = match self.object {
            logic::PutObject::Target(found) => (Some(found), None),
            logic::PutObject::Arg(reference) => (None, Some(reference)),
            logic::PutObject::Selection(_) => (None, None),
        };
        let effect = logic::Effect {
            kind: terms::EffectKind::PutIntoZone {
                zone,
                counters: Vec::new(),
                from: self.from,
                tapped: self.tapped,
                enters_face: self.enters_face,
                library_position: self.library_position,
            },
            follow_ups: [None, None, None, None],
            then: None,
            duration: terms::Duration::Instant,
            target,
            affected: None,
            may: None,
            object,
        };
        match self.attacking {
            Some(player) => effect.then(|moved| card_text::attack_with(moved, player)),
            None => effect,
        }
    }
}

fn selection_in_library(
    selection: terms::Selection,
    from: Option<terms::ZoneName>,
    tapped: bool,
    enters_face: Option<terms::Face>,
    library: terms::Library,
    position: terms::LibraryPosition,
) -> logic::Effect {
    card_text::choose(selection.count, selection.filter).then(|chosen| {
        let put = logic::PutEffect {
            object: logic::PutObject::Arg(chosen.object()),
            from,
            tapped,
            enters_face,
            attacking: None,
            library_position: Some(position),
        };
        match position {
            terms::LibraryPosition::Top => put.on_top_of(library),
            terms::LibraryPosition::Bottom => put.on_bottom_of(library),
        }
    })
}

/// The `ReturnToHand` cost part of a put into the owner’s hand (702.49a): a fixed
/// number chosen from a filter. A target, a named object (`put(THIS)`), a put
/// stating `.from(..)`, or a put anywhere else cannot be that cost.
fn return_to_hand_cost(object: &logic::PutObject, zone: terms::Zone) -> Option<logic::Cost> {
    if zone != HAND.of(terms::arg_ref::OWNER) {
        return None;
    }
    let (count, filter) = match object {
        logic::PutObject::Selection(selection) => {
            let count = selection.fixed_count()?;
            if selection.fixed_minimum() != Some(count) {
                return None;
            }
            (count, selection.filter.clone())
        }
        logic::PutObject::Target(_) | logic::PutObject::Arg(_) => return None,
    };
    Some(logic::Cost {
        mana: logic::Mana::default(),
        parts: vec![terms::CostPart::ReturnToHand { count, filter }],
    })
}

#[cfg(test)]
mod tests {
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::card_text;
    use crate::creature;
    use crate::logic;
    use crate::terms;
    use crate::terms::arg_ref::{DEFENDING_PLAYER, OWNER};

    use crate::card_text::one;

    use super::PutEffect;

    #[test]
    fn test_usage() {
        let effect = PutEffect {
            object: logic::PutObject::Target(card_text::target(1, creature())),
            from: None,
            tapped: false,
            enters_face: None,
            attacking: None,
            library_position: None,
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
                library_position: None,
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
            attacking: None,
            library_position: None,
        }
        .into(HAND.of(OWNER));
        assert!(from_role.target.is_none());
        assert!(from_role.object.is_some());
        let from_zone = PutEffect {
            object: logic::PutObject::Target(card_text::target(1, creature())),
            from: None,
            tapped: false,
            enters_face: None,
            attacking: None,
            library_position: None,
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
            attacking: None,
            library_position: None,
        }
        .tapped()
        .into(HAND.of(OWNER));
        assert!(matches!(
            tapped.kind,
            terms::EffectKind::PutIntoZone { tapped: true, .. }
        ));
        let attacking = PutEffect {
            object: logic::PutObject::Target(card_text::target(1, creature())),
            from: None,
            tapped: true,
            enters_face: None,
            attacking: None,
            library_position: None,
        }
        .attacking(DEFENDING_PLAYER)
        .into(HAND.of(OWNER));
        assert_eq!(
            attacking.then.as_deref().map(|follow_up| &follow_up.kind),
            Some(&terms::EffectKind::BecomeAttacking {
                objects: terms::ArgRef::Created,
                player: DEFENDING_PLAYER,
            }),
            "attacking expands to becoming attacking after the put"
        );
        let target_cost: logic::Cost =
            card_text::put(card_text::target(1, creature())).into(HAND.of(OWNER)).into();
        assert_eq!(
            target_cost,
            logic::Cost::not_a_cost(),
            "a put of a target has no cost form"
        );
        let from_cost: logic::Cost =
            card_text::put(one(creature())).from(GRAVEYARD).into(HAND.of(OWNER)).into();
        assert_eq!(
            from_cost,
            logic::Cost::not_a_cost(),
            "a put stating .from(..) has no cost form"
        );
    }
}

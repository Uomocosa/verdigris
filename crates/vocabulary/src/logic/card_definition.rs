use crate::card_text;
use crate::keywords;
use crate::logic;
use crate::terms;
use atomic_delegate_macros::{atomic_delegate, atomic_delegates};
use bevy::prelude::Component;

/// A card's printed faces: each face's name, cost, type line, power and toughness,
/// and text box.
///
/// 712.8. Each face of a double-faced card that isn’t a meld card has its own set of
/// characteristics. The front face of each meld card and the combined face formed by a
/// meld pair each has its own set of characteristics.
///
/// 712.8d While a double-faced permanent has its front face up, it has only the
/// characteristics of its front face.
///
/// 712.8e While a nonmodal double-faced permanent has its back face up, it has only the
/// characteristics of its back face. However, its mana value is calculated using the
/// mana cost of its front face. If a permanent is copying the back face of a nonmodal
/// double-faced permanent (even if the object representing that copy is itself a
/// double-faced permanent), the mana value of that permanent is 0. See rule 202.3b.
///
/// Reading a face's fields (`name`, `cost`, `type_line`, …) goes through `Deref` to
/// the face that's up, which is 712.8d/e for a permanent. The mana-value exception
/// (712.8e) is not `Deref`'s: mana value is computed from the printed characteristics
/// in the layers, and a back face's own cost is not its mana value.
#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub enum CardDefinition {
    /// One printed face.
    Single(logic::CardFace),
    /// Two printed faces (712.1), with the face that's up. Which face is up is not
    /// 110.5's face up / face down status.
    DoubleFaced {
        kind: logic::DoubleFacedKind,
        front: Box<logic::CardFace>,
        back: Box<logic::CardFace>,
        up: terms::Face,
    },
    /// 709.1. Split cards have two card faces on a single card. The back of a split
    /// card is the normal Magic card back.
    ///
    /// `left` is the front (top) half, `right` the back (bottom) half;
    /// `front()`/`back()` return them.
    /// `shared_type_line` is 709.5’s shared type line (Rooms): each half shares the
    /// types and subtypes listed on it (709.5a). Outside the stack the card’s
    /// characteristics are those of its two halves combined (709.4), read through
    /// `CastForm::considered_definition`; direct field reads through `Deref` see the
    /// left half, so a rule that needs the CR characteristics of a split card reads
    /// the considered definition, as it does for a cast form (601.3e).
    ///
    /// # Notes
    ///
    /// The unlocked designations of 709.5c–e (Rooms) are not modelled yet: no Room
    /// card is in the pool today.
    Split {
        left: Box<logic::CardFace>,
        right: Box<logic::CardFace>,
        shared_type_line: Option<logic::TypeLine>,
    },
}

impl std::ops::Deref for CardDefinition {
    type Target = logic::CardFace;

    #[atomic_delegate(CardDefinition, Deref)]
    fn deref(&self) -> &Self::Target {}
}

impl std::ops::DerefMut for CardDefinition {
    #[atomic_delegate(CardDefinition, DerefMut)]
    fn deref_mut(&mut self) -> &mut Self::Target {}
}

impl CardDefinition {
    #[must_use]
    pub fn from_artifact(name: impl Into<terms::CardName>, cost: logic::Mana) -> Self {
        Self::Single(logic::CardFace {
            name: name.into(),
            cost,
            stated_colors: Vec::new(),
            type_line: logic::TypeLine {
                supertypes: Vec::new(),
                types: vec![terms::CardType::Artifact],
                subtypes: Vec::new(),
            },
            power_toughness: None,
            loyalty: None,
            lit_up: Vec::new(),
            text: Vec::new(),
            added_keywords: Vec::new(),
        })
    }

    #[must_use]
    pub fn from_enchantment(name: impl Into<terms::CardName>, cost: logic::Mana) -> Self {
        Self::Single(logic::CardFace {
            name: name.into(),
            cost,
            stated_colors: Vec::new(),
            type_line: logic::TypeLine {
                supertypes: Vec::new(),
                types: vec![terms::CardType::Enchantment],
                subtypes: Vec::new(),
            },
            power_toughness: None,
            loyalty: None,
            lit_up: Vec::new(),
            text: Vec::new(),
            added_keywords: Vec::new(),
        })
    }

    /// 306.5a The loyalty of a planeswalker card not on the battlefield is equal to the number
    /// printed in its lower right corner.
    ///
    /// 306.5b A planeswalker has the intrinsic ability “This permanent enters with a number of
    /// loyalty counters on it equal to its printed loyalty number.” This ability creates a
    /// replacement effect (see rule 614.1c).
    ///
    /// # Notes
    ///
    /// 306.5d loyalty abilities (rule 606) are not modelled yet: no loyalty ability can be
    /// written on a card today. 306.8 damage to a planeswalker removing loyalty counters is
    /// not modelled yet, and neither is the 704.5i state-based action for loyalty 0.
    #[must_use]
    pub fn from_planeswalker(
        name: impl Into<terms::CardName>,
        cost: logic::Mana,
        loyalty: u32,
    ) -> Self {
        Self::Single(logic::CardFace {
            name: name.into(),
            cost,
            stated_colors: Vec::new(),
            type_line: logic::TypeLine {
                supertypes: Vec::new(),
                types: vec![terms::CardType::Planeswalker],
                subtypes: Vec::new(),
            },
            power_toughness: None,
            loyalty: Some(loyalty),
            lit_up: Vec::new(),
            text: vec![logic::Ability::from(card_text::statics::enters_with(
                crate::terms::Amount::from(loyalty) * crate::LOYALTY,
            ))],
            added_keywords: Vec::new(),
        })
    }
}

#[atomic_delegates]
impl CardDefinition {
    #[must_use]
    pub fn abilities<const N: usize>(self, list: [logic::Ability; N]) -> Self {}

    #[must_use]
    pub fn spell(self, effect: impl Into<logic::Effect>) -> Self {}

    #[must_use]
    pub fn triggered(self, ability: terms::TriggeredAbility) -> Self {}

    #[must_use]
    pub fn colors(&self) -> Vec<terms::Color> {}

    #[must_use]
    pub fn spell_ability(&self) -> Option<&logic::Effect> {}

    pub fn triggered_abilities(&self) -> impl Iterator<Item = terms::TriggeredAbility> + '_ {}

    pub fn activated_abilities(&self) -> impl Iterator<Item = &terms::ActivatedAbility> {}

    #[must_use]
    pub fn ordered_activated_abilities(&self) -> Vec<terms::ActivatedAbility> {}

    pub fn continuous_abilities(&self) -> impl Iterator<Item = &terms::Continuous> {}

    pub fn replacement_abilities(&self) -> impl Iterator<Item = &terms::Replacement> {}

    pub fn keyword_continuous_abilities(&self) -> Vec<terms::Continuous> {}

    pub fn keywords(&self) -> impl Iterator<Item = logic::Keyword> + '_ {}

    /// Every text-changing ability printed on this card (overload, cleave), in printed
    /// order, each stamped with its keyword instance.
    #[must_use]
    pub fn text_changes(&self) -> Vec<terms::TextChange> {}

    /// 702.37a: every face-down ability printed on this card (morph today), in printed order.
    #[must_use]
    pub fn face_down_abilities(&self) -> Vec<terms::FaceDownAbility> {}

    /// 702.143a: every foretell ability printed on this card, in printed order.
    #[must_use]
    pub fn foretell_abilities(&self) -> Vec<terms::ForetellAbility> {}

    /// 702.170a: every plot ability printed on this card, in printed order.
    #[must_use]
    pub fn plot_abilities(&self) -> Vec<terms::PlotAbility> {}

    /// 702.62a: every suspend ability printed on this card, in printed order.
    #[must_use]
    pub fn suspend_abilities(&self) -> Vec<terms::SuspendAbility> {}

    /// 116.2: every special action printed on this card (suspend, companion, foretell,
    /// plot today), in printed order.
    #[must_use]
    pub fn special_actions(&self) -> Vec<terms::SpecialAction> {}

    /// 116.2: the special action written by the keyword with this id (702.170a plot's
    /// action is not 702.143a foretell's), if this card has that keyword.
    #[must_use]
    pub fn special_action_for(&self, id: terms::KeywordId) -> Option<terms::SpecialAction> {}

    /// 702.160a: every prototype ability printed on this card, in printed order.
    #[must_use]
    pub fn prototype_abilities(&self) -> Vec<terms::PrototypeAbility> {}

    /// 702.47a: every splice ability printed on this card, in printed order, read
    /// from the written `Modification::Splice` carriers its keywords wrote
    /// (`THIS.splice_onto(quality, cost).functions_in(HAND)`), never from a
    /// keyword id. Each ability carries the enclosing keyword's id, the record
    /// the splice cost is paid under at 601.2f–h.
    #[must_use]
    pub fn splice_abilities(&self) -> Vec<terms::SpliceAbility> {}

    /// 708.11: what is applied while this permanent is being turned face up under `cause`
    /// (702.37b megamorph's counter when its cost was paid; a printed “As [this permanent] is
    /// turned face up” replacement for any cause).
    #[must_use]
    pub fn turned_up_modifications(
        &self,
        cause: &terms::EventId,
    ) -> Vec<terms::TurnedUpModification> {
    }

    #[must_use]
    pub fn alternative_cast_cost_from(&self, zone: terms::ZoneName) -> Option<terms::ActionCost> {}

    /// Every alternative cost from `zone`, in printed order (118.9a).
    #[must_use]
    pub fn alternative_cast_costs_from(&self, zone: terms::ZoneName) -> Vec<terms::ActionCost> {}

    /// Every additional cost this card's keywords grant, in printed order (702.33a kicker).
    #[must_use]
    pub fn additional_cast_costs(&self) -> Vec<terms::ActionCost> {}

    #[must_use]
    pub fn has_mana_ability(&self) -> bool {}

    #[must_use]
    pub fn with_card(self, module: &'static str) -> Self {}

    #[must_use]
    pub fn enchant(&self) -> Option<logic::Filter> {}

    /// The players who may pay this spell’s generic mana, chosen by its caster as it is cast
    /// (702.132a assist: “you may choose another player. … the player you chose may pay for
    /// any amount of the generic mana”). Read from the `MayPayBy` modifications its keywords
    /// write, never from a keyword id.
    #[must_use]
    pub fn may_pay_generic_by(&self) -> Option<logic::Filter> {}

    /// Every quality of a second commander this card allows, in printed order
    /// (702.124h–m partner abilities: “You may designate two … cards as your
    /// commander rather than one if …”). Empty when the card has no partner
    /// ability. Read from the `MayBeCommanderWith` modifications its keywords
    /// write, never from a keyword id.
    #[must_use]
    pub fn may_be_commander_with(&self) -> Vec<logic::Filter> {}

    /// Turn the card over so its other face is up (701.27a, 701.28a), returning whether
    /// anything happened. Nothing happens for a single-faced card (701.27c, 701.28c,
    /// 712.9), for a meld card (712.4c, 712.9), or when the face it would turn to is an
    /// instant or sorcery face (701.27d, 701.28d, 712.10).
    pub fn turn_over(&mut self) -> bool {}
}

impl CardDefinition {
    /// The front printed face (712.8a: the only face outside the battlefield and
    /// stack).
    #[must_use]
    pub fn front(&self) -> &logic::CardFace {
        match self {
            Self::Single(face) => face,
            Self::DoubleFaced { front, .. } => front,
            Self::Split { left, .. } => left,
        }
    }

    /// The back printed face, if this card has one (712.1).
    #[must_use]
    pub fn back(&self) -> Option<&logic::CardFace> {
        match self {
            Self::Single(_) => None,
            Self::DoubleFaced { back, .. } => Some(back),
            Self::Split { right, .. } => Some(right),
        }
    }

    /// Which printed face is up (712.8d/e). A single-faced card's only face is up.
    #[must_use]
    pub const fn up(&self) -> terms::Face {
        match self {
            Self::Single(_) | Self::Split { .. } => terms::Face::Front,
            Self::DoubleFaced { up, .. } => *up,
        }
    }

    /// Turn the card so `face` is up. A single-faced card has no back to turn to, so
    /// nothing changes (712.8a).
    pub const fn set_up(&mut self, face: terms::Face) {
        if let Self::DoubleFaced { up, .. } = self {
            *up = face;
        }
    }

    /// This card with its front face up, as it is outside the battlefield and stack
    /// (712.8a).
    #[must_use]
    pub const fn front_face_up(mut self) -> Self {
        self.set_up(terms::Face::Front);
        self
    }

    /// The kind of double-faced card (712.1), if this card is double-faced.
    #[must_use]
    pub const fn kind(&self) -> Option<logic::DoubleFacedKind> {
        match self {
            Self::Single(_) | Self::Split { .. } => None,
            Self::DoubleFaced { kind, .. } => Some(*kind),
        }
    }

    /// 712.19. If an effect instructs a player to choose a card name, the player may
    /// choose the name of either face of a double-faced card but not both.
    ///
    /// Every printed face's name, front first: one for a single-faced card, both for
    /// a double-faced card. Which name applies is the caller's question (712.19
    /// picks one face, 712.8d/e give only the up face's characteristics).
    #[must_use]
    pub fn names(&self) -> Vec<&terms::CardName> {
        match self {
            Self::Single(face) => vec![&face.name],
            Self::DoubleFaced { front, back, .. } => vec![&front.name, &back.name],
            Self::Split { left, right, .. } => vec![&left.name, &right.name],
        }
    }
}

#[rustfmt::skip]
impl CardDefinition {
    #[must_use] pub const fn is_front_face_up(&self) -> bool { matches!(self.up(), terms::Face::Front) }

    /// 712.1: whether this card has two printed faces.
    #[must_use] pub const fn is_double_faced(&self) -> bool { matches!(self, Self::DoubleFaced { .. }) }

    /// 709.1: whether this card is a split card (two halves on one card).
    #[must_use] pub const fn is_split(&self) -> bool { matches!(self, Self::Split { .. }) }


    #[must_use]
    pub fn has_keyword(&self, keyword: &logic::Keyword) -> bool { self.keywords().any(|candidate| candidate == *keyword) }

    /// 702.37a: the face-down ability with this keyword id, if this card has one.
    #[must_use]
    pub fn face_down_ability(&self, id: terms::KeywordId) -> Option<terms::FaceDownAbility> { self.face_down_abilities().into_iter().find(|ability| ability.id == id) }

    /// 702.160a: the prototype ability with this keyword id, if this card has one.
    #[must_use]
    pub fn prototype_ability(&self, id: terms::KeywordId) -> Option<terms::PrototypeAbility> { self.prototype_abilities().into_iter().find(|ability| ability.id == id) }


    #[must_use]
    pub fn at<E: logic::RoleSet, F, R>(self, trigger: impl Into<card_text::abilities::typed_trigger::TypedTrigger<E>>, effect: F) -> Self where E::Handle: Default, F: FnOnce(E::Handle) -> R, R: Into<logic::Effect> { self.whenever(trigger, effect) }

    #[must_use]
    pub fn when<E: logic::RoleSet, F, R>(self, trigger: impl Into<card_text::abilities::typed_trigger::TypedTrigger<E>>, effect: F) -> Self where E::Handle: Default, F: FnOnce(E::Handle) -> R, R: Into<logic::Effect> { self.whenever(trigger, effect) }

    #[must_use]
    pub fn whenever<E: logic::RoleSet, F, R>(self, trigger: impl Into<card_text::abilities::typed_trigger::TypedTrigger<E>>, effect: F) -> Self where E::Handle: Default, F: FnOnce(E::Handle) -> R, R: Into<logic::Effect> { self.triggered(card_text::whenever(trigger, effect)) }
}

impl CardDefinition {
    #[must_use]
    pub fn keyword(mut self, keyword: logic::Keyword) -> Self {
        self.text.push(logic::Ability::from(keyword));
        self
    }

    #[must_use]
    pub fn supertype(mut self, supertype: terms::Supertype) -> Self {
        self.type_line.supertypes.push(supertype);
        self
    }

    #[must_use]
    pub fn subtype(mut self, subtype: terms::SubtypeId) -> Self {
        self.type_line.subtypes.push(subtype);
        self
    }

    /// 717.1: the circled numbers lit up on this Attraction printing, printed on the
    /// card itself (`multiple Attraction cards with the same English name may have
    /// different numbers lit up`), so 702.159a's visit ability reads them off the card
    /// it is on rather than carrying them as its own parameter.
    #[must_use]
    pub fn lit_up(mut self, lit_up: impl IntoIterator<Item = u32>) -> Self {
        self.lit_up = lit_up.into_iter().collect();
        self
    }

    #[must_use]
    pub fn creature(mut self, power_toughness: terms::PowerToughness) -> Self {
        if !self.type_line.types.contains(&terms::CardType::Creature) {
            self.type_line.types.push(terms::CardType::Creature);
        }
        self.power_toughness = Some(power_toughness);
        self
    }

    /// 301.7a Each Vehicle has a printed power and toughness, but it has these
    /// characteristics only if it’s also a creature. See rule 208.3.
    ///
    /// Printed values without the creature type (unlike `creature(..)`, which adds
    /// both).
    #[must_use]
    pub fn power_toughness(mut self, power_toughness: terms::PowerToughness) -> Self {
        self.power_toughness = Some(power_toughness);
        self
    }

    /// 308.1: add the kindred card type to this card's type line (308.2: printed
    /// first, before the other card type: "Kindred Enchantment — Faerie").
    #[must_use]
    pub fn kindred(mut self) -> Self {
        if !self.type_line.types.contains(&terms::CardType::Kindred) {
            self.type_line.types.insert(0, terms::CardType::Kindred);
        }
        self
    }

    #[must_use]
    pub fn artifact(mut self) -> Self {
        if !self.type_line.types.contains(&terms::CardType::Artifact) {
            self.type_line.types.push(terms::CardType::Artifact);
        }
        self
    }

    /// 702.102a: whether any half of this card has fuse. Fuse is printed in each
    /// half’s text, so either half carrying it puts it on the card. Reads what the
    /// keyword wrote (`CastBothHalves` functioning in hand), never its id.
    #[must_use]
    pub fn has_fuse(&self) -> bool {
        let has_fuse = |face: &logic::CardFace| {
            face.text.iter().any(|ability| {
                let logic::Ability::Static(terms::StaticAbility::Keyword(keyword)) = ability else {
                    return false;
                };
                keyword.abilities().iter().any(|modification| {
                    matches!(
                        modification,
                        terms::Modification::CastBothHalves(both_halves)
                            if both_halves.functions_in == Some(terms::ZoneName::Hand)
                    )
                })
            })
        };
        match self {
            Self::Split { left, right, .. } => has_fuse(left) || has_fuse(right),
            Self::Single(face) => has_fuse(face),
            Self::DoubleFaced { front, back, .. } => has_fuse(front) || has_fuse(back),
        }
    }

    /// 702.139a: the condition printed on this card’s companion ability (“Companion—
    /// [Condition]”), if the card writes a companion reveal before the game begins
    /// (103.2b). Reads what the keyword wrote (`RevealCompanion`), never its id.
    #[must_use]
    pub fn companion_condition(&self) -> Option<logic::Condition> {
        let from_face = |face: &logic::CardFace| {
            face.text.iter().find_map(|ability| {
                let logic::Ability::Static(terms::StaticAbility::Keyword(keyword)) = ability else {
                    return None;
                };
                keyword.abilities().iter().find_map(|modification| match modification {
                    terms::Modification::RevealCompanion(reveal) => Some(reveal.condition.clone()),
                    _ => None,
                })
            })
        };
        match self {
            Self::Split { left, right, .. } => from_face(left).or_else(|| from_face(right)),
            Self::Single(face) => from_face(face),
            Self::DoubleFaced { front, back, .. } => from_face(front).or_else(|| from_face(back)),
        }
    }

    /// 702.106a/702.106f: what the card's hidden agenda (or its double agenda variant)
    /// wrote: how many names are secretly chosen as the card is put into the command
    /// zone, and whether it is turned face down as it is put there. Reads the written
    /// carrier (`SecretlyChosenNames`), never the keyword's id, so a card carrying
    /// only the id string has no secretly chosen names.
    #[must_use]
    pub fn secretly_chosen_names(&self) -> Option<logic::SecretlyChosenNames> {
        let found = |face: &logic::CardFace| {
            face.text.iter().find_map(|ability| {
                let logic::Ability::Static(terms::StaticAbility::Keyword(keyword)) = ability else {
                    return None;
                };
                keyword.abilities().iter().find_map(|modification| match modification {
                    terms::Modification::SecretlyChosenNames(names) => Some((**names).clone()),
                    _ => None,
                })
            })
        };
        match self {
            Self::Split { left, right, .. } => found(left).or_else(|| found(right)),
            Self::Single(face) => found(face),
            Self::DoubleFaced { front, back, .. } => found(front).or_else(|| found(back)),
        }
    }

    /// 702.127a: whether the named half of this split card has aftermath. Aftermath is
    /// found on the half it applies to (709.3a: only the chosen half is evaluated), so
    /// the other half does not gain its graveyard-only restriction or its exile instead.
    #[must_use]
    pub fn aftermath_on(&self, face: terms::Face) -> bool {
        let has_aftermath = |half: &logic::CardFace| {
            half.text.iter().any(|ability| {
                matches!(ability, logic::Ability::Static(terms::StaticAbility::Keyword(keyword)) if keyword.id == keywords::aftermath::ID)
            })
        };
        match self {
            Self::Split { left, .. } if face == terms::Face::Front => has_aftermath(left),
            Self::Split { right, .. } if face == terms::Face::Back => has_aftermath(right),
            _ => false,
        }
    }

    #[must_use]
    pub fn with_enter_tapped(mut self) -> Self {
        self.text.push(logic::Ability::from(card_text::statics::enter_tapped()));
        self
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text::cards;
    use crate::keywords;
    use crate::logic;
    use crate::terms;

    use crate::card_text;

    use crate::creature;
    use crate::events;

    #[test]
    fn test_usage() {
        let bears = cards::creature(
            "Grizzly Bears",
            logic::Mana {
                generic: 1,
                green: 1,
                ..logic::Mana::default()
            },
            terms::PowerToughness {
                power: 2,
                toughness: 2,
            },
        );
        assert_eq!(bears.type_line.types, vec![terms::CardType::Creature]);
        assert_eq!(bears.colors(), vec![terms::Color::Green]);
        assert!(!bears.is_double_faced(), "712.1: one printed face");
        assert_eq!(bears.kind(), None);
        assert_eq!(bears.up(), terms::Face::Front);
        assert!(bears.is_front_face_up());
        assert_eq!(bears.back(), None);
        assert_eq!(bears.names(), vec![&bears.front().name]);
        assert_eq!(
            bears.clone().front_face_up().names(),
            vec![&bears.front().name],
            "712.8a: outside the battlefield and stack only the front face"
        );
        let indestructible =
            logic::Keyword::from_plain(terms::KeywordId("test/indestructible"), Vec::new);
        let myr = cards::artifact_creature(
            "Darksteel Myr",
            logic::Mana {
                generic: 3,
                ..logic::Mana::default()
            },
            terms::PowerToughness {
                power: 0,
                toughness: 1,
            },
        )
        .keyword(indestructible.clone());
        assert_eq!(myr.keywords().collect::<Vec<_>>(), vec![indestructible]);
        let spell = cards::instant("Murder", logic::Mana::default())
            .spell(card_text::destroy(card_text::target(1, creature())));
        assert_eq!(
            spell.spell_ability(),
            Some(&card_text::destroy(card_text::target(1, creature())))
        );
        let creature_face = |name: &str, power: i32, toughness: i32| {
            cards::creature(
                name,
                logic::Mana::default(),
                terms::PowerToughness { power, toughness },
            )
            .front()
            .clone()
        };
        let mut ludevic = logic::CardDefinition::DoubleFaced {
            kind: logic::DoubleFacedKind::Nonmodal,
            front: Box::new(creature_face("Ludevic's Test Subject", 0, 3)),
            back: Box::new(creature_face("Ludevic's Abomination", 13, 13)),
            up: terms::Face::Front,
        };
        assert!(ludevic.is_double_faced(), "712.1: a double-faced card");
        assert_eq!(ludevic.kind(), Some(logic::DoubleFacedKind::Nonmodal));
        assert_eq!(*ludevic.name, "Ludevic's Test Subject");
        assert_eq!(
            ludevic.power_toughness,
            Some(terms::PowerToughness {
                power: 0,
                toughness: 3
            })
        );
        assert_eq!(
            ludevic.names().iter().map(|name| name.as_str()).collect::<Vec<_>>(),
            vec!["Ludevic's Test Subject", "Ludevic's Abomination"],
            "712.19: either face's name, not both at once"
        );
        ludevic.set_up(terms::Face::Back);
        assert_eq!(ludevic.up(), terms::Face::Back);
        assert!(!ludevic.is_front_face_up());
        assert_eq!(*ludevic.name, "Ludevic's Abomination");
        assert_eq!(
            ludevic.power_toughness,
            Some(terms::PowerToughness {
                power: 13,
                toughness: 13
            })
        );
        assert_eq!(*ludevic.front().name, "Ludevic's Test Subject");
        assert_eq!(
            ludevic.back().map(|face| face.name.as_str()),
            Some("Ludevic's Abomination")
        );
        assert_eq!(
            *ludevic.front_face_up().name,
            "Ludevic's Test Subject",
            "712.8a: only the front face outside the battlefield and stack"
        );
    }

    #[test]
    fn a_split_card_has_two_names_and_fuse_from_either_half() {
        let printed = cards::split(
            cards::sorcery("Alive", logic::Mana::default()),
            cards::sorcery("Well", logic::Mana::default()).keyword(keywords::fuse()),
        );
        assert!(printed.is_split(), "709.1");
        assert!(!printed.is_double_faced(), "709.1 is not 712.1");
        assert_eq!(printed.front().name.as_str(), "Alive");
        assert_eq!(printed.back().map(|face| face.name.as_str()), Some("Well"));
        assert_eq!(
            printed.names().iter().map(|name| name.as_str()).collect::<Vec<_>>(),
            vec!["Alive", "Well"],
            "709.4a: two names, either may be chosen, not both"
        );
        assert!(
            printed.has_fuse(),
            "702.102a: fuse printed on either half is on the card"
        );
        let id_only = cards::split(
            cards::sorcery("Alive", logic::Mana::default()),
            cards::sorcery("Well", logic::Mana::default()).keyword(logic::Keyword::from_plain(
                terms::KeywordId("702.102a/fuse"),
                Vec::new,
            )),
        );
        assert!(
            !id_only.has_fuse(),
            "702.102a: the engine reads what fuse wrote (cast both halves in hand), not its id"
        );
    }

    #[test]
    fn a_companion_condition_is_read_from_what_the_keyword_wrote() {
        let printed = cards::creature(
            "Grizzly Bears",
            logic::Mana::default(),
            terms::PowerToughness {
                power: 2,
                toughness: 2,
            },
        )
        .keyword(keywords::companion(logic::Condition::True));
        assert_eq!(
            printed.companion_condition(),
            Some(logic::Condition::True),
            "702.139a: the printed companion condition"
        );
        let id_only = cards::creature(
            "Grizzly Bears",
            logic::Mana::default(),
            terms::PowerToughness {
                power: 2,
                toughness: 2,
            },
        )
        .keyword(logic::Keyword::from_plain(
            terms::KeywordId("702.139/companion"),
            Vec::new,
        ));
        assert_eq!(
            id_only.companion_condition(),
            None,
            "702.139a: the engine reads what the keyword wrote (reveal this companion), \
             not its id"
        );
    }

    #[test]
    fn hidden_agenda_names_are_read_from_what_the_keyword_wrote() {
        use crate::COMMAND;
        use crate::card_text::secretly_choose_names;

        let conspiracy = cards::conspiracy("Immediate Action").keyword(keywords::hidden_agenda());
        assert_eq!(
            conspiracy.secretly_chosen_names(),
            Some(secretly_choose_names(1).when_put_into(COMMAND).face_down()),
            "702.106a: as you put this conspiracy card into the command zone, turn it face down and secretly choose a card name"
        );
        let double = cards::conspiracy("Summoner's Bond").keyword(keywords::double_agenda());
        assert_eq!(
            double.secretly_chosen_names(),
            Some(secretly_choose_names(2).when_put_into(COMMAND).face_down()),
            "702.106f: secretly name two different cards rather than one"
        );
        let id_only = cards::conspiracy("Immediate Action").keyword(logic::Keyword::from_plain(
            terms::KeywordId("702.106/hidden-agenda"),
            Vec::new,
        ));
        assert_eq!(
            id_only.secretly_chosen_names(),
            None,
            "702.106a: the engine reads what hidden agenda wrote (one name, face down, into the command zone), not its id"
        );
    }

    #[test]
    fn card_macro_lists_one_ability_per_line() {
        let vigilant = logic::Keyword::from_plain(terms::KeywordId("test/vigilance"), Vec::new);
        let definition = cards::creature(
            "Grizzly Bears",
            logic::Mana {
                generic: 1,
                green: 1,
                ..logic::Mana::default()
            },
            terms::PowerToughness {
                power: 2,
                toughness: 2,
            },
        )
        .abilities([
            logic::Ability::from(vigilant.clone()),
            logic::Ability::from(card_text::all(creature()).gain(vigilant.clone())),
        ]);
        assert_eq!(
            definition.keywords().collect::<Vec<_>>(),
            vec![vigilant.clone()]
        );
        assert_eq!(definition.triggered_abilities().count(), 0);
        let continuous = definition.continuous_abilities().collect::<Vec<_>>();
        assert_eq!(continuous.len(), 1);
        assert_eq!(
            continuous[0].modification,
            terms::Modification::Characteristic(terms::Layered::GainKeyword(vigilant))
        );
    }

    #[test]
    fn card_macro_accepts_zero_abilities() {
        let definition = cards::creature(
            "Grizzly Bears",
            logic::Mana {
                generic: 1,
                green: 1,
                ..logic::Mana::default()
            },
            terms::PowerToughness {
                power: 2,
                toughness: 2,
            },
        )
        .abilities([]);
        assert_eq!(definition.keywords().count(), 0);
        assert_eq!(definition.triggered_abilities().count(), 0);
    }

    #[test]
    fn card_macro_accepts_an_enters_tapped_replacement() {
        let definition = cards::land("Gruul Guildgate", []).with_enter_tapped();
        assert_eq!(
            definition.text,
            [logic::Ability::from(card_text::statics::enter_tapped())]
        );
    }

    #[test]
    #[should_panic(expected = "write one RestrictionId by hand")]
    fn card_macro_rejects_two_cants_on_one_event() {
        let definition = cards::creature(
            "Test Double Cant",
            logic::Mana {
                generic: 2,
                ..logic::Mana::default()
            },
            terms::PowerToughness {
                power: 1,
                toughness: 1,
            },
        )
        .abilities([
            logic::Ability::from(
                card_text::all(creature()).cant::<events::Draw>(events::Draw::PLAYER),
            ),
            logic::Ability::from(
                card_text::all(creature()).cant::<events::Draw>(events::Draw::PLAYER),
            ),
        ])
        .with_card("card_definition::tests");
        assert_eq!(definition.continuous_abilities().count(), 2);
    }
}

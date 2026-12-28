use crate::card_text;
use crate::events;
use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;

/// A reference to an event argument or to a value derived from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArgRef {
    Arg(terms::ArgId),
    ControllerOf(terms::ArgId),
    OwnerOf(terms::ArgId),
    SourceOf(terms::ArgId),
    DefendingPlayerOf(terms::ArgId),
    /// A role of the triggering event stored on the ability being resolved.
    TriggerArg(terms::ArgId),
    /// The controller of an object named by the trigger event (“that player”, 702.21a).
    ControllerOfTriggerArg(terms::ArgId),
    /// The new object an event's object became, in the zone it moved to (400.7e).
    NewObjectIn {
        object: terms::ArgId,
        zone: terms::ArgId,
    },
    /// 401.2/608.2h: the top card of a player's library, read when the effect resolves.
    TopCardOfLibrary {
        player: terms::ArgId,
    },
    /// The objects created by the effect whose result is being applied.
    Created,
    /// The objects a player chose while the effect resolved (608.2d).
    Chosen,
    /// 701.20e: the one looked-at card the player picked (“one of them”). Resolves to the first
    /// of the objects the look's follow-up is applied with.
    LookedOne,
    /// 701.20e: the looked-at cards the player did not pick (“the rest”), in the order they were
    /// looked at. Resolves to every object the follow-up is applied with after the first.
    /// Chained after a move that has its own `then`, “the rest” resolves to nothing.
    LookedRest,
    /// 701.13a: the last card exiled from the top of a library (“that card”). Resolves to the
    /// last of the objects the follow-up is applied with.
    ExiledLast,
    /// 701.13a: the cards exiled from the top of a library that were not cast (“all cards exiled
    /// this way that weren't cast”, 702.85a). Resolves to every object the follow-up that puts
    /// them on the bottom is applied with.
    ExiledNotCast,
    /// 701.20a: the revealed cards the player picked to cast (“you may cast any of those
    /// cards”, 702.60a). Resolves to every object the follow-up that casts them is applied with.
    RevealedChosen,
    /// 701.20a: the revealed cards that were not cast (“all revealed cards not cast this way”,
    /// 702.60a). Resolves to every object the follow-up that puts them on the bottom is
    /// applied with.
    RevealedNotCast,
    /// Each opponent of the ability's controller other than the defending player (702.116a:
    /// “for each opponent other than defending player”). A set of players, not one: only an
    /// effect that applies per opponent (702.116a's tapped-and-attacking token copies) reads
    /// it, pairing objects with those opponents in turn order.
    OtherOpponents,
    /// The player of the current `for_each` round (702.116a: “for each opponent other
    /// than defending player, … attacking that player”). Resolves only while a
    /// `for_each` effect is applied, to that round's player.
    EachPlayer,
    /// One concrete object, substituted by the effect performer when a symbolic
    /// reference (the applying ability's source) becomes a lasting requirement
    /// naming that object (702.39a: block _this_ creature).
    Entity(bevy::prelude::Entity),
    /// 702.174a: the opponent chosen as the spell's gift cost was paid (“the chosen
    /// player”, 702.174d–i). Resolves from the spell on the stack to the player recorded
    /// when the gift cost was paid; a spell whose gift was not promised has none.
    GiftRecipient,
    /// 607.2a: the cards the resolving ability's linked pair exiled (“the exiled card”), read from
    /// the exile zone for that ability's source and pair. Resolves to every such card; the
    /// effect performer acts on each.
    ExiledByPair,
    /// 115.1/608.2c: the player chosen as the target at the given index of the resolving spell
    /// or ability's chosen targets (“target player”, as in “tap all lands target player
    /// controls”). The index counts every chosen target in the order the targets were chosen
    /// (115.1d, 601.2c); it resolves only while the spell or ability resolves.
    ChosenTargetPlayer(u32),
}

/// The controller of the spell or ability being written.
pub const YOU: terms::ArgRef = events::AbilityContext::SPELL_OR_ABILITY.controller();

/// Each opponent of the ability's controller other than the defending player (702.116a).
pub const OTHER_OPPONENTS: terms::ArgRef = terms::ArgRef::OtherOpponents;

/// 110.2a If an effect instructs a player to put an object onto the battlefield, that object enters
/// the battlefield under that player’s control unless the effect states otherwise.
///
/// # See also
///
/// 610.3c An object returned to the battlefield this way returns under its owner’s control unless
/// otherwise specified.
pub const OWNER: terms::ArgRef = terms::ArgRef::OwnerOf(events::MoveToZone::OBJECT);

/// The player taking a hook action (`Hooked::<E>::PLAYER`). Resolves against any event's arguments
/// because a hook's player argument is named `player` (103.6, 603.5).
pub const HOOKED_PLAYER: terms::ArgRef = terms::ArgRef::Arg(terms::ArgId("player"));

/// The player a creature attacks, in an “attacks a player” trigger (508.1b, 508.3a).
///
/// # See also
///
/// 508.1b If the defending player controls any planeswalkers, is the protector of any battles, or
/// the game allows the active player to attack multiple other players, the active player announces
/// which player, planeswalker, or battle each of the chosen creatures is attacking.
///
/// # Notes
///
/// The `Attack` event carries the attacked player in `player` at every stage, so this is that
/// argument, not the attacker's `DefendingPlayerOf` marker; see `events::Attack`.
pub const ATTACKED_PLAYER: terms::ArgRef = terms::ArgRef::Arg(events::Attack::PLAYER);

/// The attacking creature a blocker blocks, in a “blocks a creature” trigger (509.3b).
pub const BLOCKED_CREATURE: terms::ArgRef = terms::ArgRef::Arg(events::DeclareBlocker::ATTACKER);

/// The blocking creature in a “becomes blocked by a creature” trigger (509.3d).
pub const BLOCKING_CREATURE: terms::ArgRef = terms::ArgRef::Arg(events::DeclareBlocker::BLOCKER);

/// The defending player of the source of the spell or ability being written.
///
/// # See also
///
/// 506.2. During the combat phase, the active player is the attacking player; creatures that player
/// controls may attack. During the combat phase of a two-player game, the nonactive player is the
/// defending player; that player, planeswalkers they control, and battles they protect may be
/// attacked.
pub const DEFENDING_PLAYER: terms::ArgRef =
    terms::ArgRef::DefendingPlayerOf(events::AbilityContext::SPELL_OR_ABILITY);

/// 702.174a/d: “the chosen player” of a gift — the opponent chosen as the spell's gift cost.
pub const GIFT_RECIPIENT: terms::ArgRef = terms::ArgRef::GiftRecipient;

#[rustfmt::skip]
impl From<terms::ArgId> for ArgRef {
    fn from(id: terms::ArgId) -> Self { Self::Arg(id) }
}

#[rustfmt::skip]
impl From<terms::This> for ArgRef {
    fn from(_: terms::This) -> Self { Self::SourceOf(events::AbilityContext::SPELL_OR_ABILITY) }
}

#[rustfmt::skip]
impl From<logic::You> for ArgRef {
    fn from(_: logic::You) -> Self { YOU }
}

#[atomic_delegates]
impl ArgRef {
    /// This object gets the change (as `THIS.get(..)`, for an object named by a reference).
    #[must_use]
    pub fn get<G: logic::Gets>(self, got: G) -> G::Output {}

    /// This player controls at least one permanent matching the filter (CR 108.4).
    #[must_use]
    pub fn control(self, filter: logic::Filter) -> logic::Condition {}

    /// Apply the modification to this object for a stated duration (611.2a).
    pub fn apply(self, modification: terms::Modification) -> logic::Lasting {}

    /// 608.2g/118.9: cast this card during resolution paying `cost` rather than its mana
    /// cost. The enclosing keyword stamps its id and the zone the ability functions in,
    /// so neither is named here.
    #[must_use]
    pub fn cast_for(self, cost: logic::Mana) -> logic::Effect {}

    /// This object attacks this turn if able (508.1d).
    pub fn must_attack(self) -> logic::Lasting {}
}

#[rustfmt::skip]
impl ArgRef {
    /// This object gains the ability (611.2a).
    pub fn gain(self, ability: impl Into<logic::Ability>) -> logic::Lasting {
        card_text::gain(ability).object_from(self)
    }

    /// Gain the given amount of life.
    #[must_use]
    pub fn gain_life(self, amount: impl Into<terms::Amount>) -> logic::Effect {
        card_text::gain_life(amount).affected_by(self)
    }

    /// Lose the given amount of life.
    #[must_use]
    pub fn lose_life(self, amount: impl Into<terms::Amount>) -> logic::Effect {
        card_text::lose_life(amount).affected_by(self)
    }

    /// Pay a cost (118.12a).
    #[must_use]
    pub fn pay(self, cost: impl Into<terms::ScaledCost>) -> logic::Effect {
        card_text::pay(cost).affected_by(self)
    }

    /// Sacrifice the named object, or the chosen number of permanents (CR 701.21a).
    #[must_use]
    pub fn sacrifice(self, what: impl Into<terms::Sacrificed>) -> logic::Effect {
        card_text::sacrifice(what).affected_by(self)
    }

    /// This player exiles the named object (702.115a: “that player exiles the top card”).
    #[must_use]
    pub fn exile(self, what: impl Into<terms::Exiled>) -> logic::Effect {
        self.do_(card_text::exile(what).into())
    }

    /// This player copies the named spell (707.10; 702.144a: “That player copies the
    /// spell”).
    #[must_use]
    pub fn copy(self, object: impl Into<Self>) -> logic::Effect {
        logic::Effect::from(card_text::copy(object)).affected_by(self)
    }

    /// This player draws that many cards (702.174e: “The chosen player draws a card”).
    #[must_use]
    pub fn draw(self, count: impl Into<terms::Amount>) -> logic::Effect {
        card_text::draw(count).affected_by(self)
    }

    /// This player creates that many tokens (702.174d: “The chosen player creates a Food
    /// token”).
    #[must_use]
    pub fn create(
        self,
        count: impl Into<terms::Amount>,
        token: impl card_text::TokenToCreate,
    ) -> card_text::effects::CreateEffect {
        card_text::create(count, token).affected_by(self)
    }

    /// This player takes an extra turn (702.174g: “The chosen player takes an extra turn”).
    #[must_use]
    pub fn take_an_extra_turn(self) -> logic::Effect {
        card_text::take_an_extra_turn().affected_by(self)
    }

    /// This object or player is [designation]: it carries the designation.
    #[must_use]
    pub fn is(self, designation: terms::Designation) -> logic::Condition {
        logic::Condition::HasDesignation(designation).of(self)
    }

    /// This role is one of the objects matching [what] (the `ArgId` form, for a role).
    #[must_use]
    pub fn is_a(self, what: impl Into<logic::Filter>) -> logic::Condition {
        what.into().of(self)
    }

    /// This role is in [zone] (the `ArgId` form, for a role).
    #[must_use]
    pub fn is_in(self, zone: terms::Zone) -> logic::Condition {
        card_text::in_zone(zone).of(self)
    }
}

impl ArgRef {
    /// “Its controller” / “that player” for an object role (108.4, 702.21a).
    #[must_use]
    pub const fn controller(self) -> Self {
        match self {
            Self::TriggerArg(id) => Self::ControllerOfTriggerArg(id),
            Self::Arg(id) => Self::ControllerOf(id),
            Self::ControllerOf(_)
            | Self::OwnerOf(_)
            | Self::SourceOf(_)
            | Self::DefendingPlayerOf(_)
            | Self::NewObjectIn { .. }
            | Self::TopCardOfLibrary { .. }
            | Self::ControllerOfTriggerArg(_)
            | Self::Entity(_)
            | Self::Created
            | Self::Chosen
            | Self::LookedOne
            | Self::LookedRest
            | Self::ExiledLast
            | Self::ExiledNotCast
            | Self::RevealedChosen
            | Self::RevealedNotCast
            | Self::GiftRecipient
            | Self::ExiledByPair
            | Self::ChosenTargetPlayer(_)
            | Self::EachPlayer
            | Self::OtherOpponents => self,
        }
    }

    #[must_use]
    pub fn do_(self, effect: logic::Effect) -> logic::Effect {
        if effect.affected.is_some() {
            effect
        } else {
            logic::Effect {
                affected: Some(terms::Subject::One(self)),
                ..effect
            }
        }
    }
}

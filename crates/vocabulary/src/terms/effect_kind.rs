use crate::logic;
use crate::logic::{Keyword, TokenDefinition};
use crate::terms;

/// The kind of thing a card's effect does.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EffectKind {
    Damage(terms::Amount),
    Destroy,
    Regenerate,
    Exile,
    /// 400.3. If an object would go to any library, graveyard, or hand other than its owner’s,
    /// it goes to its owner’s corresponding zone.
    ///
    /// `zone` names the destination; `terms::Zone::Battlefield` carries the player the object
    /// enters under (110.2a, 610.3c); `counters` are put on the new permanent as it enters
    /// (122.6a).
    ///
    /// # See also
    ///
    /// 110.2a If an effect instructs a player to put an object onto the battlefield, that object
    /// enters the battlefield under that player’s control unless the effect states otherwise.
    ///
    /// 122.6a If an object enters the battlefield with counters on it, the effect causing the
    /// object to be given counters may specify which player puts those counters on it. If the
    /// effect doesn’t specify a player, the object’s controller puts those counters on it.
    PutIntoZone {
        zone: terms::Zone,
        counters: Vec<terms::CounterAmount>,
        /// 400.7. The zone the object must be in when the move resolves; otherwise nothing moves.
        from: Option<terms::ZoneName>,
    },
    Counter,
    /// 701.3a To attach an Aura, Equipment, or Fortification to an object or player means to take
    /// it from where it currently is and put it onto that object or player. If something is
    /// attached to a permanent on the battlefield, it’s customary to place it so that it’s
    /// physically touching the permanent. An Aura, Equipment, or Fortification can’t be
    /// attached to an object or player it couldn’t enchant, equip, or fortify, respectively.
    Attach,
    /// 701.7a. The number of tokens is read when the effect resolves (608.2h).
    CreateTokens {
        count: terms::Amount,
        definition: TokenDefinition,
    },
    Draw(terms::Amount),
    Mill(terms::Amount),
    LoseLife(terms::Amount),
    /// 122.1. A counter is a marker placed on an object or player that modifies its characteristics
    /// and/or interacts with a rule, ability, or effect. Counters are not objects and have no
    /// characteristics. Notably, a counter is not a token, and a token is not a counter. Counters
    /// with the same name or description are interchangeable.
    PutCounters {
        kind: terms::CounterId,
        amount: terms::Amount,
    },
    /// 122.1. Counters with the same name or description are interchangeable.
    RemoveCounters {
        kind: terms::CounterId,
        amount: terms::Amount,
    },
    /// 122.5. If an effect says to “move” a counter, it means to remove that counter from the
    /// object it’s currently on and put it onto a second object. If either of these actions
    /// isn’t possible, it’s not possible to move a counter, and no counter is removed from or
    /// put onto anything. This may occur if the first and second objects are the same object;
    /// if the first object doesn’t have the appropriate kind of counter on it; if the second
    /// object can’t have counters put onto it; or if either object is no longer in the correct
    /// zone.
    ///
    /// # Notes
    ///
    /// 122.5: "the second object can’t have counters put onto it" has no engine hook today. The
    /// performer checks object identity, counter supply and zone/counter-eligibility, but a
    /// card that forbids counters on the recipient cannot yet veto the move.
    ///
    /// # See also
    ///
    /// 122.6. Some spells and abilities refer to counters being put on an object. This refers to
    /// putting counters on that object while it’s on the battlefield and also to an object that’s
    /// given counters as it enters the battlefield.
    MoveCounters {
        kind: terms::CounterId,
        amount: terms::Amount,
        from: terms::ArgRef,
    },
    GainLife(terms::Amount),
    SetLifeTotal(u32),
    Discard(terms::Amount),
    /// 701.21a. A player can’t sacrifice something that isn’t a permanent, or something that’s a
    /// permanent they don’t control. The filter says which permanents the effect may sacrifice.
    Sacrifice {
        count: terms::Amount,
        filter: logic::Filter,
    },
    /// 701.21a. Sacrifice one named permanent rather than choosing permanents matching a filter.
    SacrificeObject,
    /// 701.21a / 603.7c. Sacrifice every object a reference names, even several of them.
    SacrificeObjects(terms::ArgRef),
    /// 603.7. An effect creates a delayed triggered ability that can do something at a later time.
    CreateDelayedTrigger(Box<terms::TriggeredAbility>),
    /// 508.4. A creature put onto the battlefield attacking is attacking without being declared,
    /// so “attacks” abilities do not trigger for it (508.3a).
    ///
    /// `player` is the player being attacked (508.1b, 508.4), not the controller of the objects:
    /// mobilize passes the defending player from the `Attack` event.
    BecomeAttacking {
        objects: terms::ArgRef,
        player: terms::ArgRef,
    },
    ModifyPowerToughness {
        power: i32,
        toughness: i32,
    },
    /// A power/toughness change whose amounts are counted when the effect resolves (608.2h).
    ModifyVariablePowerToughness {
        power: terms::Amount,
        toughness: terms::Amount,
    },
    DoublePower,
    GainKeyword(Keyword),
    /// 613.1b Layer 2: Control-changing effects are applied. The new controller is resolved when
    /// the effect is created (608.2h), not when the layer applies it.
    GainControl,
    /// 701.26b To untap a permanent, rotate it back to the upright position from a sideways
    /// position. Only tapped permanents can be untapped.
    Untap,
    /// 702.112b
    ///
    /// Renowned is a designation that has no rules meaning other than to act as a marker that the
    /// renown ability and other spells and abilities can identify. Only permanents can be or become
    /// renowned. Once a permanent becomes renowned, it stays renowned until it leaves the
    /// battlefield. Renowned is neither an ability nor part of the permanent’s copiable values.
    BecomeDesignation(terms::Designation),
    BecomeColor(Vec<terms::Color>),
    AdditionalPhase(logic::Phase),
    ExtraTurn,
    WinTheGame,
    /// 104.3a A player can concede the game at any time. A player who concedes leaves the game
    /// immediately. That player loses the game.
    LoseTheGame,
    /// 701.19a If the effect of a resolving spell or ability regenerates a permanent, it creates a
    /// replacement effect that protects the permanent the next time it would be destroyed this
    /// turn. In this case, “Regenerate [permanent]” means “The next time [permanent] would be
    /// destroyed this turn, instead remove all damage marked on it and its controller taps it. If
    /// it’s an attacking or blocking creature, remove it from combat.”
    RegenerationApplied,
    /// 120.6. Damage marked on a creature remains until the cleanup step, even if that permanent
    /// stops being a creature. If the total damage marked on a creature is greater than or
    /// equal to its toughness, that creature has been dealt lethal damage and is destroyed as a
    /// state-based action (see rule 704). All damage marked on a permanent is removed when it
    /// regenerates (see rule 701.19, “Regenerate”) and during the cleanup step (see rule
    /// 514.2).
    RemoveAllDamage,
    /// 103.6a If a card allows a player to begin the game with that card on the battlefield, the
    /// player taking this action puts that card onto the battlefield.
    BeginTheGameOnTheBattlefield,
    DestroyAll(logic::Filter),
    /// Each object matching the filter is affected by the nested effect. The matched set is fixed
    /// when the effect resolves, so each object gets its own copy of the nested effect.
    Each(logic::Filter, Box<Self>),
    Conditional {
        when: logic::Condition,
        then: Box<Self>,
        otherwise: Box<Self>,
    },
    /// 603.5, 608.2d: "[player] may [then]. If they don't, [otherwise]" - one choice, made
    /// while the effect is applied, picks one whole instruction. Unlike `Conditional`, each
    /// branch is an `Effect` with its own subject, target and follow-ups.
    MayOrElse {
        then: Box<logic::Effect>,
        otherwise: Box<logic::Effect>,
    },
    /// 118.12. "[A player] may [do something]. If [that player] [does, doesn't, or can't],
    /// [effect]": the action is a cost, paid when the spell or ability resolves. `cost` is paid
    /// `times` times, counted at resolution (608.2h, 702.24b); the whole set is paid or none of it
    /// (702.24a "Partial payments aren't allowed").
    Pay(terms::ScaledCost),
    /// The empty branch of a conditional effect: resolving it performs nothing.
    Nothing,
}

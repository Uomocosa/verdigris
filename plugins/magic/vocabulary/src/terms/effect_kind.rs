use atomic_delegate_macros::atomic_delegates;

use crate::logic;
use crate::logic::{Keyword, TokenDefinition};
use crate::terms;

/// The kind of thing a card's effect does.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum EffectKind {
    Damage(terms::Amount),
    Destroy,
    /// 701.27a To transform a permanent, turn it over so that its other face is up. Only
    /// permanents represented by double-faced tokens and double-faced cards can transform.
    /// (See rule 712, “Double-Faced Cards.”)
    Transform,
    /// 701.28a To convert a permanent, turn it so that its other face is up. This follows
    /// rules 701.27a–f, 712.9–10, and 712.18. Those rules apply to converting a permanent
    /// just as they apply to transforming a permanent.
    Convert,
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
        /// The zone the object must be in when the move resolves; otherwise nothing moves (400.7).
        from: Option<terms::ZoneName>,
        /// 614.1c: the object enters the battlefield tapped (“put onto the battlefield
        /// tapped”, 702.49a). Only meaningful for a battlefield destination.
        tapped: bool,
        /// 712.14a: the object enters with its other face up (“Return this card to the
        /// battlefield transformed”, 702.167a). Only meaningful for a battlefield destination.
        enters_face: Option<terms::Face>,
        /// 401.4: “on top of” or “on the bottom of” a library. `None` is a plain put, which
        /// appends the object at the bottom of a library. Only meaningful for a library
        /// destination.
        library_position: Option<terms::LibraryPosition>,
    },
    Counter,
    /// 701.3a To attach an Aura, Equipment, or Fortification to an object or player means to take
    /// it from where it currently is and put it onto that object or player. If something is
    /// attached to a permanent on the battlefield, it’s customary to place it so that it’s
    /// physically touching the permanent. An Aura, Equipment, or Fortification can’t be
    /// attached to an object or player it couldn’t enchant, equip, or fortify, respectively.
    Attach,
    /// 701.3d To “unattach” an Equipment from a creature means to move it away from that creature
    /// so the Equipment is on the battlefield but is not equipping anything.
    Detach,
    /// 701.12d Some spells or abilities may instruct a player to exchange cards in one zone with
    /// cards in a different zone (for example, exiled cards and cards in a player’s hand).
    ///
    /// 701.12a A spell or ability may instruct players to exchange something (for example, life
    /// totals or control of two permanents) as part of its resolution. When such a spell or
    /// ability resolves, if the entire exchange can’t be completed, no part of the exchange
    /// occurs.
    ///
    /// 701.12e If a card in one zone is exchanged with a card in a different zone, and either of
    /// them is attached to an object, that card stops being attached to that object and the other
    /// card becomes attached to that object.
    ///
    /// `with` says which cards may be chosen for the other half of the exchange; the exchanging
    /// player chooses one while the effect resolves (608.2d).
    Exchange(logic::Filter),
    /// 701.7a To create one or more tokens with certain characteristics, put the specified
    /// number of tokens with the specified characteristics onto the battlefield.
    ///
    /// The number of tokens is read when the effect resolves (608.2h).
    CreateTokens {
        count: terms::Amount,
        definition: TokenDefinition,
        /// “Those tokens enter tapped” (614.1d): each token enters tapped. The token's own
        /// definition does not say so, so a copy of it does not enter tapped.
        enters_tapped: bool,
        /// “Those tokens enter … attacking [player]” (702.181a, 508.4): each token enters
        /// attacking that player, without being declared, so “attacks” abilities do not
        /// trigger for it (508.4). Resolved when the effect resolves (608.2h).
        attacking: Option<terms::ArgRef>,
    },
    /// 707.2. When copying an object, the copy acquires the copiable values of the original
    /// object’s characteristics and, for an object on the stack, choices made when casting or
    /// activating it (mode, targets, the value of X, whether it was kicked, how it will affect
    /// multiple targets, and so on). The copiable values are the values derived from the text
    /// printed on the object (that text being name, mana cost, color indicator, card type,
    /// subtype, supertype, rules text, power, toughness, and/or loyalty), as modified by other
    /// copy effects, by its face-down status, and by “as . . . enters” and “as . . . is turned
    /// face up” abilities that set power and toughness (and may also set additional
    /// characteristics). Other effects (including type-changing and text-changing effects),
    /// status, counters, and stickers are not copied.
    ///
    /// A copy effect may modify a characteristic as part of the copying process (707.9b),
    /// and the final set of values for that characteristic becomes part of the copiable values
    /// of the copy. Create tokens that are copies of
    /// the named object, read when the effect resolves (608.2h: information from a specific
    /// object is determined once, when the effect is applied), with the stated exceptions
    /// to its copiable values. A copy of an instant or sorcery spell creates no token
    /// (111.5), and a copy of an object that no longer exists creates no token (111.12).
    ///
    /// # Notes
    ///
    /// "except it's [color]" with the copied mana cost kept cannot be expressed yet: a
    /// card's colors are computed as its cost symbols plus its stated colors, so replacing
    /// the colors while keeping a colored mana cost would union the two. No card here
    /// needs that combination.
    CreateCopyTokens {
        count: terms::Amount,
        source: terms::ArgRef,
        /// The token's colors, replacing the copied colors when set (707.9b).
        colors: Option<Vec<terms::Color>>,
        /// Subtypes the token has in addition to the copied types.
        additional_subtypes: Vec<terms::SubtypeId>,
        /// The token's power and toughness, replacing the copied values when set.
        power_toughness: Option<terms::PowerToughness>,
        /// The token has no mana cost (702.128a).
        no_mana_cost: bool,
        /// Keywords appended to the copied card text.
        keyword_grants: Vec<logic::Keyword>,
        /// The tokens enter tapped (702.116a copy tokens are “tapped”): the copied
        /// definition gains the enters-tapped static (614.1c) as it is copied.
        enters_tapped: bool,
        /// “created … tapped and attacking that player” (702.116a, 508.4): each token
        /// enters attacking that player. Resolved when the effect resolves (608.2h).
        attacking: Option<terms::ArgRef>,
    },
    /// 707.10. To copy a spell, activated ability, or triggered ability means to put a copy
    /// of it onto the stack; a copy of a spell isn’t cast and a copy of an activated ability
    /// isn’t activated.
    ///
    /// `count` says how many copies (“copy it for each …”, 702.40a/702.69a; once,
    /// 702.144a). The copies are put under the effect’s affected player (707.10), or
    /// the resolving spell’s controller when the effect names none; 702.144a names the
    /// opponent chosen while the effect resolves (“choose an opponent. That player
    /// copies the spell”).
    /// `except` names a keyword whose spell ability the copies leave out (707.10, 702.50a “copy
    /// this spell except for its epic ability”).
    CopySpell {
        count: terms::Amount,
        except: Option<terms::KeywordId>,
    },
    /// 707.12. An effect that instructs a player to cast a copy of an object (and not just copy a
    /// spell) follows the rules for casting spells, except that the copy is created in the same
    /// zone the object is in and then cast while another spell or ability is resolving.
    ///
    /// The effect's subject is the object to copy (702.99a: "you may copy the encoded card").
    /// The copy is created in the subject's current zone, owned by the player who creates it
    /// (707.10). If the subject is no longer in a zone when the effect is applied, there is
    /// nothing to copy (608.2h) and no copy is created.
    CopyCard,
    /// 701.13a: exile cards from the top of `zone` until a card matching `until` turns up
    /// (that card is exiled too and stops the exile; 702.85a “exile cards from the top of your
    /// library until you exile a nonland card whose mana value is less than this spell's mana
    /// value”). The follow-up is applied once the cards are in exile, with
    /// `logic::ExiledFromTop` naming the last card exiled and the ones not cast.
    ExileFromTop {
        zone: terms::Zone,
        until: logic::Filter,
        then: Option<Box<logic::Effect>>,
    },
    /// Cast the named card without paying its mana cost (702.88a).
    CastWithoutPaying,
    /// Cast every object the reference names without paying its mana cost (702.60a: “you may
    /// cast any of those cards … without paying their mana costs”).
    CastObjects(terms::ArgRef),
    /// 608.2g: cast the named card during resolution by paying this alternative cost
    /// rather than its mana cost (118.9).
    CastForAlternativeCost(Box<terms::ActionCost>),
    /// 701.20a: reveal the top `count` cards of `zone` (“reveal the top N cards of your
    /// library”, 702.60a). `filter` names the revealed cards the follow-up may pick from
    /// (702.60a: “with the same name as this spell”). The follow-up is applied once the pick
    /// is made, with `logic::Revealed` naming the picked cards and the ones not cast.
    RevealTop {
        count: u32,
        zone: terms::Zone,
        filter: Option<logic::Filter>,
        then: Option<Box<logic::Effect>>,
    },
    /// 701.20a: reveal the named cards (“reveal it”, 702.29e; “reveal that card”,
    /// 702.53a). The reference names the cards shown (a search's found cards are
    /// `ArgRef::Created`).
    Reveal(terms::ArgRef),
    /// 701.20e: look at the top `count` cards of `zone` (“look at the top N cards of your
    /// library”). The follow-up is applied once, after the player picks one of them, with
    /// `logic::Looked` naming that card and the rest.
    LookAtTop {
        count: u32,
        zone: terms::Zone,
        then: Option<Box<logic::Effect>>,
    },
    /// Put each object the reference names into `zone`, one move per object, in the order given
    /// (702.75a “put the rest on the bottom of your library”). The objects live in the kind, so
    /// the put keeps them when it follows another effect with `&`. With `random_order` the put
    /// shuffles the objects first (702.75a “… in a random order”, through `GameRng`, 701.24a).
    PutObjects {
        objects: terms::ArgRef,
        zone: terms::Zone,
        random_order: bool,
        /// 401.4: the specific position in the library.
        position: terms::LibraryPosition,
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
    /// Counters with the same name or description are interchangeable (122.1).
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
    IncreaseSpeed(terms::Amount),
    SetLifeTotal(u32),
    Discard(terms::Amount),
    /// 701.23a To search for a card in a zone, look at all cards in that zone (even if it’s a
    /// hidden zone) and find a card that matches the given description.
    ///
    /// 701.23b If a player is searching a hidden zone for cards with a stated quality, such as a
    /// card with a certain card type or color, that player isn’t required to find some or all of
    /// those cards even if they’re present in that zone.
    Search {
        count: terms::Amount,
        zone: terms::Zone,
        filter: logic::Filter,
        /// The follow-up, applied once with the found cards as `logic::Found`. It lives in the
        /// kind so it survives `&` as a follow-up.
        then: Option<Box<logic::Effect>>,
    },
    /// 701.24a To shuffle a library or a face-down pile of cards, randomize the cards within it
    /// so that no player knows their order.
    Shuffle {
        zone: terms::Zone,
    },
    /// 701.24c: “shuffle [objects] into [a library]”. The objects are the effect's target or
    /// object; the performer moves each object into `zone` and then shuffles that library for
    /// each object's owner, even if an object is moved elsewhere instead (701.24c, 903.9b) or
    /// is no longer where it was expected to be.
    ShuffleObjects {
        zone: terms::Zone,
    },
    /// 701.21a To sacrifice a permanent, its controller moves it from the battlefield directly
    /// to its owner’s graveyard. A player can’t sacrifice something that isn’t a permanent, or
    /// something that’s a permanent they don’t control. Sacrificing a permanent doesn’t destroy
    /// it, so regeneration or other effects that replace destruction can’t affect this action.
    ///
    /// The filter says which permanents the effect may sacrifice.
    Sacrifice {
        count: terms::Amount,
        filter: logic::Filter,
    },
    /// Sacrifice one named permanent rather than choosing permanents matching a filter (701.21a).
    SacrificeObject,
    /// Sacrifice every object a reference names, even several of them (701.21a, 603.7c).
    SacrificeObjects(terms::ArgRef),
    /// Exile every object a reference names, even several of them (701.13a, 603.7c: myriad's
    /// tokens leave at end of combat, 702.116a).
    ///
    /// # Notes
    ///
    /// A follow-up on several exiled objects runs once after the moves, not per
    /// object, unless it is the pure 406.3 face-down mark, which travels on every
    /// move. A mark joined with a follow-up of its own is not pure, so several
    /// objects exiled face down with a follow-up still run it once, and the mark
    /// reaches only the object that follow-up resolves to, if any: 406.3a says
    /// “A card exiled face down has no characteristics”, and 406.3 says a card
    /// “can’t be examined by any player except when instructions allow it”.
    /// Fix: split the mark from its joined follow-up in `exile_objects`, put the
    /// mark on every move and run the rest once.
    ExileObjects(terms::ArgRef),
    /// 608.2d If an effect of a spell or ability offers any choices other than choices already
    /// made as part of casting the spell, activating the ability, or otherwise putting the spell
    /// or ability on the stack, the player announces these while applying the effect.
    ///
    /// The objects are chosen while the effect resolves, not as targets when the spell or
    /// ability goes on the stack (115.10a). `purpose` names the choice for the rule that
    /// answers it; `then` on the effect says what happens to each chosen object.
    Choose {
        count: terms::Amount,
        filter: logic::Filter,
        purpose: terms::ChoiceId,
    },
    /// 603.7. An effect may create a delayed triggered ability that can do something at a later
    /// time. A delayed triggered ability will contain “when,” “whenever,” or “at,” although that
    /// word won’t usually begin the ability.
    CreateDelayedTrigger(Box<terms::TriggeredAbility>),
    /// A creature put onto the battlefield attacking is attacking without being declared, so
    /// “attacks” abilities do not trigger for it (508.4, 508.3a).
    ///
    /// `player` is the player being attacked (508.1b, 508.4), not the controller of the objects:
    /// mobilize passes the defending player from the `Attack` event.
    BecomeAttacking {
        objects: terms::ArgRef,
        player: terms::ArgRef,
    },
    /// A power/toughness change (“gets +1/+1”, “gets −1/−1”): fixed amounts are
    /// `Amount::SignedFixed`, amounts counted when the effect resolves (608.2h)
    /// ride the same variant as ordinary `Amount`s.
    ModifyPowerToughness {
        power: terms::Amount,
        toughness: terms::Amount,
    },
    DoublePower,
    GainKeyword(Keyword),
    /// Apply the stated modification to the object for the effect's duration (611.2a): the
    /// generic lasting transport for a `Modification::Rule` a spell or ability creates.
    ApplyModification(terms::Modification),
    /// 613.1b Layer 2: Control-changing effects are applied.
    ///
    /// The new controller is resolved when the effect is created (608.2h), not when the layer
    /// applies it.
    GainControl,
    /// 701.26a To tap a permanent, turn it sideways from an upright position. Only untapped
    /// permanents can be tapped.
    Tap,
    /// 701.26b To untap a permanent, rotate it back to the upright position from a sideways
    /// position. Only tapped permanents can be untapped.
    Untap,
    /// 702.26b If a permanent phases out, its status changes to “phased out.”
    PhaseOut,
    /// 702.26c If a permanent phases in, its status changes to “phased in.”
    PhaseIn,
    /// 708.2a If a face-up permanent is turned face down by a spell or ability that doesn’t list
    /// any characteristics for that object, it becomes a 2/2 face-down creature with no text,
    /// no name, no subtypes, and no mana cost.
    TurnFaceDown(terms::FaceDownCharacteristics),
    /// 702.112b
    ///
    /// Renowned is a designation that has no rules meaning other than to act as a marker that the
    /// renown ability and other spells and abilities can identify. Only permanents can be or become
    /// renowned. Once a permanent becomes renowned, it stays renowned until it leaves the
    /// battlefield. Renowned is neither an ability nor part of the permanent’s copiable values.
    BecomeDesignation(terms::Designation),
    /// 607.2a
    ///
    /// If an object has an activated or triggered ability printed on it that instructs a player to
    /// exile one or more cards and an ability printed on it that refers either to “the exiled
    /// cards” or to cards “exiled with [this object],” these abilities are linked. The second
    /// ability refers only to cards in the exile zone that were put there as a result of an
    /// instruction to exile them in the first ability.
    ///
    /// The effect's object is linked to `to` under `designation` (607.1): each keeps the
    /// other in its `LinkedObjects` under that designation.
    LinkObjects {
        to: terms::ArgRef,
        designation: terms::Designation,
    },
    /// 702.95b A creature becomes “paired” with another as the result of a soulbond ability.
    ///
    /// The effect's object becomes paired with `partner`; each keeps the other in its
    /// `PairedWith`.
    Pair {
        partner: terms::ArgRef,
    },
    BecomeColor(Vec<terms::Color>),
    AdditionalPhase(logic::Phase),
    ExtraTurn,
    /// 701.51b To open an Attraction, move the top card of your Attraction deck off the
    /// Attraction deck, turn it face up, and put it onto the battlefield under your control.
    OpenAttraction,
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
    /// Each object matching the filter is affected by the nested effect. The matched set is fixed
    /// when the effect resolves, so each object gets its own copy of the nested effect.
    Each(logic::Filter, Box<Self>),
    /// “For each [player], [effect]” (702.116a, 702.141a): the nested effect is applied
    /// once per named player, in turn order, with that player as `EachPlayer` inside it.
    /// A `then` after a `for_each` sees every object created in every round.
    ///
    /// # Notes
    ///
    /// A `may` inside the nested effect is asked once per round (608.2d): resolution
    /// expands the rounds into chained instructions before applying the first one
    /// (`expand_for_each_may` in `r608_2_r608_2c_resolve`), each round a choice of its
    /// own. Without a `may` the rounds stay one instruction, and a `then` after it
    /// sees every object created in every round.
    ForEachPlayers {
        players: logic::Players,
        effect: Box<logic::Effect>,
    },
    /// “For each [object], [effect]”: the nested effect is applied once per object
    /// matching the filter, with that object as `EachObject` inside it. The rounds
    /// are applied in the same pass, so the actions are taken simultaneously
    /// (608.2f), as with `destroy(each(..))`.
    ForEachObjects {
        filter: logic::Filter,
        effect: Box<logic::Effect>,
    },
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
    /// "[A player] may [do something]. If [that player] [does, doesn't, or can't], [effect]":
    /// the action is a cost, paid when the spell or ability resolves (118.12). `cost` is paid
    /// `times` times, counted at resolution (608.2h, 702.24b); the whole set is paid or none of it
    /// (702.24a "Partial payments aren't allowed").
    Pay(terms::ScaledCost),
    /// The bulleted options of a modal spell or ability (700.2), in the order written on the
    /// card; which of them were chosen is stored on the spell or ability on the stack, not here.
    Modes(terms::Modes),
    /// The empty branch of a conditional effect: resolving it performs nothing.
    Nothing,
}

#[atomic_delegates]
impl EffectKind {
    pub(crate) fn stamp_paid_instance(&mut self, id: terms::KeywordId, instance: u32) {}
    pub(crate) fn fill_cast_zone(&mut self, zone: terms::ZoneName) {}
}

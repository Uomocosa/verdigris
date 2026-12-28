use crate::PLAYER;
use crate::card_text;
use crate::constants;
use crate::logic;
use crate::terms;

/// 609.7. Some effects apply to damage from a source—for example, “The next time a red source of
/// your choice would deal damage to you this turn, prevent that damage.”
///
/// 609.7a If an effect requires a player to choose a source of damage, they may choose a permanent;
/// a spell on the stack (including a permanent spell); any object referred to by an object on the
/// stack, by a replacement or prevention effect that’s waiting to apply, or by a delayed triggered
/// ability that’s waiting to trigger (even if that object is no longer in the zone it used to be
/// in); or a face-up object in the command zone.
///
/// This filter is wider than `permanent()`.
#[must_use]
pub const fn any_source() -> logic::Filter {
    logic::Filter::from_condition(logic::Condition::True)
}

/// 110.1. A permanent is a card or token on the battlefield.
#[must_use]
pub fn permanent() -> logic::Filter {
    logic::Filter::permanent()
}

/// 110.5: a permanent whose status is phased out (702.26b). An effect that specifically
/// mentions phased-out permanents still includes it (702.26e).
#[must_use]
pub fn phased_out() -> logic::Filter {
    logic::Filter::from_condition(card_text::has::<terms::PhasedOut>())
}

/// 702.89a: the "enchanted permanent" an Aura's static ability applies to.
#[must_use]
pub fn enchanted_permanent() -> logic::Filter {
    permanent() & logic::Filter::enchanted()
}

/// A creature is a permanent of the creature card type on the battlefield.
///
/// 109.2. If a spell or ability uses a description of an object that includes a card type or
/// subtype, but doesn’t refer to a specific zone or include the word “card,” “spell,” “source,” or
/// “scheme,” it means a permanent of that card type or subtype on the battlefield.
#[must_use]
pub fn creature() -> logic::Filter {
    logic::Filter::permanent() & logic::Filter::card_type(terms::CardType::Creature)
}

/// 510.1c: the creatures blocking the referenced attacker.
#[must_use]
pub fn creature_blocking(who: impl Into<terms::ArgRef>) -> logic::Filter {
    creature() & logic::Filter::from_condition(card_text::points_to::<logic::Blocking>(who))
}

/// The objects that have this keyword (CR 702.1).
#[must_use]
pub fn with(keyword: impl Into<terms::KeywordId>) -> logic::Filter {
    logic::Filter::has_keyword(keyword.into())
}

#[must_use]
pub const fn card_type(card: terms::CardType) -> logic::Filter {
    logic::Filter::card_type(card)
}

#[must_use]
pub const fn subtype(subtype: terms::SubtypeId) -> logic::Filter {
    logic::Filter::subtype(subtype)
}

#[must_use]
pub const fn supertype(supertype: terms::Supertype) -> logic::Filter {
    logic::Filter::supertype(supertype)
}

#[must_use]
pub const fn color(color: terms::Color) -> logic::Filter {
    logic::Filter::color(color)
}

#[must_use]
pub const fn white() -> logic::Filter {
    color(terms::Color::White)
}

#[must_use]
pub const fn blue() -> logic::Filter {
    color(terms::Color::Blue)
}

#[must_use]
pub const fn red() -> logic::Filter {
    color(terms::Color::Red)
}

#[must_use]
pub const fn green() -> logic::Filter {
    color(terms::Color::Green)
}

#[must_use]
pub fn land() -> logic::Filter {
    logic::Filter::permanent() & logic::Filter::card_type(terms::CardType::Land)
}

/// An artifact is a permanent of the artifact card type on the battlefield.
///
/// 109.2. If a spell or ability uses a description of an object that includes a card type or
/// subtype, but doesn’t refer to a specific zone or include the word “card,” “spell,” “source,” or
/// “scheme,” it means a permanent of that card type or subtype on the battlefield.
#[must_use]
pub fn artifact() -> logic::Filter {
    logic::Filter::permanent() & logic::Filter::card_type(terms::CardType::Artifact)
}

#[must_use]
pub fn planeswalker() -> logic::Filter {
    logic::Filter::permanent() & logic::Filter::card_type(terms::CardType::Planeswalker)
}

#[must_use]
pub const fn instant() -> logic::Filter {
    logic::Filter::card_type(terms::CardType::Instant)
}

#[must_use]
pub const fn sorcery() -> logic::Filter {
    logic::Filter::card_type(terms::CardType::Sorcery)
}

#[must_use]
pub const fn black() -> logic::Filter {
    logic::Filter::color(terms::Color::Black)
}

#[must_use]
pub fn enchantment() -> logic::Filter {
    logic::Filter::permanent() & logic::Filter::card_type(terms::CardType::Enchantment)
}

/// 205.3h: Auras are enchantments with the Aura subtype (109.2; 702.16c).
#[must_use]
pub fn aura() -> logic::Filter {
    permanent() & subtype(constants::AURA)
}

/// 205.3g: Equipment are artifacts with the Equipment subtype (109.2; 702.16d).
#[must_use]
pub fn equipment() -> logic::Filter {
    permanent() & subtype(constants::EQUIPMENT)
}

/// 205.3g: Fortifications are artifacts with the Fortification subtype (109.2; 702.16d).
#[must_use]
pub fn fortification() -> logic::Filter {
    permanent() & subtype(constants::FORTIFICATION)
}

#[must_use]
pub fn enchantment_spell() -> logic::Filter {
    logic::Filter::spell() & logic::Filter::card_type(terms::CardType::Enchantment)
}

/// 105.1. There are five colors in the Magic game: white, blue, black, red, and green.
/// 202.2. An object is the color or colors of the mana symbols in its mana cost, regardless of the
/// color of its frame.
#[must_use]
pub fn nonblack_creature() -> logic::Filter {
    creature() & !logic::Filter::color(terms::Color::Black)
}

#[must_use]
pub fn any_target() -> logic::Filter {
    creature() | logic::Filter::from(PLAYER)
}

/// "Another": the filter, but never the spell or ability's own source (e.g. "another creature").
#[must_use]
pub fn another(filter: logic::Filter) -> logic::Filter {
    filter & !logic::Filter::source()
}

#[must_use]
pub fn another_creature() -> logic::Filter {
    another(creature())
}

#[must_use]
pub fn another_permanent() -> logic::Filter {
    another(permanent())
}

/// “Another player” (702.132a: “you may choose another player”).
///
/// Every player still in the game but you: `Players::Opponents` resolves to exactly that
/// set (`logic::players`); 102.3’s team meaning of “opponent” is narrower, which is why
/// this is not spelled `OPPONENT` at its call sites.
#[must_use]
pub fn another_player() -> logic::Filter {
    logic::Filter::from(constants::OPPONENT)
}

/// 115.5. A spell or ability on the stack is an illegal target for itself.
///
/// 115.2. Only permanents are legal targets for spells and abilities, unless a spell or ability (a)
/// specifies that it can target an object in another zone or a player, or (b) targets an object
/// that can’t exist on the battlefield, such as a spell or ability. See also rule 115.4.
///
/// 112.1. A spell is a card on the stack.
#[must_use]
pub const fn spell() -> logic::Filter {
    logic::Filter::spell()
}

#[must_use]
pub fn creature_spell() -> logic::Filter {
    logic::Filter::spell() & logic::Filter::card_type(terms::CardType::Creature)
}

#[must_use]
pub fn noncreature_spell() -> logic::Filter {
    logic::Filter::spell() & !logic::Filter::card_type(terms::CardType::Creature)
}

#[must_use]
pub fn instant_spell() -> logic::Filter {
    logic::Filter::spell() & logic::Filter::card_type(terms::CardType::Instant)
}

#[must_use]
pub fn controlled_by(who: impl Into<logic::Controllers>) -> logic::Filter {
    logic::Filter::controlled_by(who)
}

#[must_use]
pub fn owned_by(players: impl Into<logic::Players>) -> logic::Filter {
    logic::Filter::owned_by(players)
}

/// 702.140a: the objects with the same owner as the referenced object.
///
/// “A non-Human creature with the same owner as this spell”: the subject's `Owner` is the
/// referenced object's owner, asked of `THIS` as `same_owner_as(THIS)`. Unlike
/// `owned_by(YOU)` (the spell's controller), this asks about the referenced object's own
/// owner (108.3), so it stays true for a copy (707.10) and for a card cast by another player.
#[must_use]
pub fn same_owner_as(who: impl Into<terms::ArgRef>) -> logic::Filter {
    let owner = match who.into() {
        terms::ArgRef::Arg(id) | terms::ArgRef::ControllerOf(id) | terms::ArgRef::SourceOf(id) => {
            terms::ArgRef::OwnerOf(id)
        }
        other => other,
    };
    logic::Filter::from_condition(card_text::conditions::points_to::<terms::Owner>(owner))
}

#[must_use]
pub fn token() -> logic::Filter {
    logic::Filter::token()
}

/// 701.26a: a tapped permanent.
#[must_use]
pub fn tapped() -> logic::Filter {
    logic::Filter::from_condition(card_text::has::<terms::Tapped>())
}

/// 903.3: a commander, a card that its owner designated as a commander.
#[must_use]
pub fn commander() -> logic::Filter {
    logic::Filter::from_condition(card_text::has::<terms::Commander>())
}

/// 702.95b: a paired creature, one that is paired with another creature.
#[must_use]
pub fn paired() -> logic::Filter {
    logic::Filter::from_condition(card_text::has::<terms::PairedWith>())
}

/// 702.95b: an unpaired creature is one that is not paired.
#[must_use]
pub fn unpaired() -> logic::Filter {
    !paired()
}

/// 702.95b: the creature another creature is paired with.
#[must_use]
pub fn paired_with(who: impl Into<terms::ArgRef>) -> logic::Filter {
    logic::Filter::from_condition(card_text::points_to::<terms::PairedWith>(who))
}

#[must_use]
pub fn card() -> logic::Filter {
    logic::Filter::card()
}

#[must_use]
pub fn attacking() -> logic::Filter {
    logic::Filter::attacking()
}

/// 509.1h: “An attacking creature with one or more creatures declared as blockers for it
/// becomes a blocked creature; one with no creatures declared as blockers for it becomes an
/// unblocked creature.”
///
/// An unblocked creature is an attacking creature with no `Blocked`
/// marker; before blockers are declared an attacker has neither marker yet, so text that
/// must wait for the declaration asks the history (`happened(..).within(THIS_COMBAT)`),
/// as ninjutsu’s activation condition does (702.49c).
#[must_use]
pub fn unblocked() -> logic::Filter {
    attacking() & logic::Filter::from_condition(!card_text::has::<terms::Blocked>())
}

/// 508.1a The active player chooses which creatures that they control, if any, will attack.
///
/// The creatures chosen in the current declaration, between choosing attackers (508.1a) and
/// becoming attacking (508.1k): not `attacking()`, which is false until 508.1k and would miss
/// a vigilance attacker in the window where optional attack costs are paid (508.1g-j).
#[must_use]
pub fn chosen_to_attack() -> logic::Filter {
    logic::Filter::from_condition(card_text::has::<terms::ChosenToAttack>())
}

/// 702.154a
///
/// Enlist represents a static ability and a triggered ability. Enlist means “As this
/// creature attacks, you may tap up to one untapped creature you control that you didn’t choose
/// to attack with and that either has haste or has been under your control continuously since
/// this turn began.
///
/// 302.6’s summoning sickness marks exactly the creatures that have not: entering the
/// battlefield and gaining control make a creature summoning sick, and the sickness lifts at
/// its controller’s turn began. “Your” is the controller of the ability asking, as in
/// `controlled_by(YOU)`, so the word is written next to it where the text says “you control”.
#[must_use]
pub fn under_your_control_since_turn_began() -> logic::Filter {
    !logic::Filter::from_condition(card_text::has::<terms::SummoningSick>())
}

#[must_use]
pub fn blocking_or_blocked_by(who: impl Into<terms::ArgRef>) -> logic::Filter {
    logic::Filter::blocking_or_blocked_by(who)
}

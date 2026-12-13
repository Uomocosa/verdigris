use derive_more::Deref;

/// The position of one activated ability in an object's ordered list of activated abilities.
///
/// 602.2a The player announces that they are activating the ability. If an activated ability is
/// being activated from a hidden zone, the card that has that ability is revealed (see rule
/// 701.20a). That ability is created on the stack as an object that’s not a card. It becomes the
/// topmost object on the stack. It has the text of the ability that created it, and no other
/// characteristics. Its controller is the player who activated the ability. The ability remains on
/// the stack until it’s countered, it resolves, or an effect moves it elsewhere.
///
/// # See also
///
/// 602.5c If an object acquires an activated ability with a restriction on its use from another
/// object, that restriction applies only to that ability as acquired from that object. It doesn’t
/// apply to other, identically worded abilities.
///
/// # Notes
///
/// The list is the printed `activated_abilities()` in text order, then each keyword's
/// `abilities()` in the order the keywords are printed. An object that gains an activated ability
/// can shift a later ability's index; 602.5c keeps each restriction with the ability it came from,
/// so the engine's history is keyed by an index that can change. No card here gains an activated
/// ability, so this is recorded as a limitation rather than fixed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct AbilityIndex(pub u32);

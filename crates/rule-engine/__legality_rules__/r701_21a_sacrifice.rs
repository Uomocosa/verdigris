use crate::cards;
use crate::events;
use crate::rules;

/// 701.21a To sacrifice a permanent, its controller moves it from the battlefield directly
/// to its owner's graveyard. A player can't sacrifice something that isn't a permanent, or
/// something that's a permanent they don't control. Sacrificing a permanent doesn't destroy
/// it, so regeneration or other effects that replace destruction can't affect this action.
///
/// # Notes
///
/// The `NOT_A_PERMANENT` restriction reads "can't sacrifice something that isn't a
/// permanent" (701.21a) as `has::<OnBattlefield>()`: a permanent controlled by another
/// player is not flagged. The gap is shared with the vocabulary copy of this restriction.
pub fn r701_21a_sacrifice() -> Vec<rules::Restriction> {
    vec![
        events::sacrifice::NOT_A_PERMANENT
            .restriction(rules::has::<cards::OnBattlefield>().of(events::Sacrifice::PERMANENT)),
    ]
}

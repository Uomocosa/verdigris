use crate::terms;
use bevy::prelude::Component;
use derive_more::Deref;

/// 110.2.
///
/// A permanent’s owner is the same as the owner of the card that represents it (unless it’s a
/// token; see rule 111.2). A permanent’s controller is, by default, the player under whose control
/// it entered the battlefield. Every permanent has a controller.
///
/// # See also
///
/// 613.1b Layer 2: Control-changing effects are applied.
///
/// 514.2. Second, the following actions happen simultaneously: all damage marked on permanents
/// (including phased-out permanents) is removed and all “until end of turn” and “this turn” effects
/// end. This turn-based action doesn’t use the stack.
///
/// # Notes
///
/// Never changed by control-changing effects: 613.1b starts from it on every layer pass, so
/// control returns when the effect ends (514.2).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Deref)]
pub struct EnteredUnder(pub terms::PlayerId);
